# Proposal

## Why

EqnTide currently stores all desktop preferences in a single unversioned `settings.json` file deserialized as one whole struct, so any removed option, incompatible field type, or future schema change during an upgrade or auto-update can cause the entire settings file to fail parsing and reset all user preferences to defaults. Introducing versioned settings files (`settings.<version>.json`) with first-launch per-field intersection merging makes settings backward- and forward-compatible across upgrades, pre-release-to-stable transitions, rollbacks, and future auto-updates without requiring manual installer scripts.

## What Changes

- Store desktop preferences in versioned files named `settings.<version>.json` (using the full SemVer release version, e.g. `settings.1.10.0.json` or `settings.1.10.0-beta.1.json`) inside the platform configuration directory, retaining prior version files indefinitely.
- On the first desktop launch of a version `<V>` whose `settings.<V>.json` does not yet exist:
  - Rename any legacy unversioned `settings.json` (from versions prior to `1.10.0`) to `settings.1.9.0.json` when `settings.1.9.0.json` does not already exist.
  - Discover existing `settings.<ver>.json` files using SemVer 2.0.0 ordering (so `1.9.0 < 1.10.0-beta.1 < 1.10.0-beta.2 < 1.10.0`), pick the newest valid source file, and atomically create `settings.<V>.json` by merging only intersecting keys with per-field validation.
- Replace whole-struct serde deserialization with per-field fault-tolerant parsing and validation backed by a single Rust source of truth for schema, defaults, and valid choices/ranges:
  - Keys present only in the source file are dropped; keys present only in the current schema take their defaults.
  - Discrete choices, enums, booleans, paths, and accents copy when valid and fall back to defaults when invalid or out of allowed options.
  - Finite numeric range settings clamp and snap to valid bounds/steps, falling back to defaults when non-finite or wrong type.
  - Map settings (`palette_shortcuts`) filter and sanitize per entry rather than resetting the whole map.
- Reconcile same-version schema or value drift in place during dev/test or manual edits: when `settings.<V>.json` already exists and its parsed JSON differs from the merged/validated JSON, rewrite it atomically once on load; when unchanged, perform zero disk writes so idle persistence invariants remain intact.
- Share release version resolution, SemVer 2.0.0 comparison, and read-only active settings path resolution in `eqntide::config` so Bridge and CLI read `settings.<V>.json` first and fall back to the highest SemVer existing settings file (or legacy `settings.json` as `1.9.0`) if Desktop has not launched yet.

## Capabilities

### New Capabilities

### Modified Capabilities

- `desktop-settings-persistence`: Migrate preferences storage from single `settings.json` to versioned `settings.<version>.json` files with SemVer-ordered first-launch merge, legacy `settings.json` -> `settings.1.9.0.json` rename, per-field fault-tolerant validation, and same-version drift reconciliation.
- `error-report-export`: Resolve `error_report_dir` from the active versioned settings file (`settings.<version>.json`, with read-only fallback to the newest existing versioned file or legacy `settings.json`) instead of a hardcoded `settings.json` path.

## Impact

- `crates/eqntide`: Shared release version (`build.rs` + `version.rs`), SemVer 2.0.0 ordering, and versioned settings path discovery in `crates/eqntide/src/config/`.
- `apps/desktop`: Refactored `apps/desktop/src/settings/` (removing `RawSettings`, introducing single-source-of-truth per-field merge/validation and directory-level startup migration), `apps/desktop/src/version.rs` delegating to `eqntide`, and `apps/desktop/src/app/` startup loading.
- `crates/eqntide-bridge` and `apps/cli`: Automatically pick up versioned read-only resolution via `eqntide::config`.
- Tests & benchmarks: Existing settings, idle persistence, and error report tests updated/expanded to cover versioned filenames, SemVer ordering, pre-release -> stable migration, legacy rename, single-field fault isolation, and same-version drift sync. No new external dependencies required.
