# Tasks

## 1. Shared Release Version and SemVer 2.0.0 Ordering in `eqntide`

- [x] 1.1 Add build-tag resolution (`crates/eqntide/build.rs`) and `crates/eqntide/src/version.rs` exposing `release_version()` plus strict SemVer 2.0.0 parsing and ordering (`1.9.0 < 1.10.0-beta.1 < 1.10.0-beta.2 < 1.10.0`), and verify unit tests pass via `cargo test -p eqntide version`
- [x] 1.2 Delegate `apps/desktop/src/version.rs` to `eqntide::version` and remove duplicate tag-resolution logic from `apps/desktop/build.rs` while preserving Windows icon/stack setup, verifying `cargo test -p eqntide-desktop version` passes

## 2. Versioned Settings Path Discovery and Read-Only Resolution in `eqntide::config`

- [x] 2.1 Add versioned filename helpers (`settings_filename_for_version`, `parse_versioned_settings_filename`, `discover_versioned_settings_files`, `resolve_settings_path_for_read_in_dir`, and `settings_json_path` returning `settings.<release_version>.json`) in `crates/eqntide/src/config/paths.rs`, and verify unit tests cover SemVer sorting (`1.10.0 > 1.9.0`, pre-release ordering), legacy `settings.json` as `1.9.0`, and ignoring unrelated filenames via `cargo test -p eqntide config`
- [x] 2.2 Update `crates/eqntide/src/config/preferences.rs` and `crates/eqntide-bridge/src/session/mod.rs` so read-only `error_report_dir` and `target` lookups check `settings.<current_version>.json` first and fall back read-only to the highest SemVer existing settings file (or legacy `settings.json`) without creating or renaming files, verifying `cargo test -p eqntide config && cargo test -p eqntide-bridge` passes

## 3. Single-Source-of-Truth Per-Field Merge Engine in `eqntide-desktop`

- [x] 3.1 Refactor `apps/desktop/src/settings/mod.rs` (and split helpers cleanly if needed per file-size conventions) to remove `RawSettings` and implement declarative per-field merging (`Settings::merge_from_object`) from `serde_json::Map<String, serde_json::Value>`, covering discrete enums/choices (reset to default on unknown/wrong type), finite numeric ranges (clamp + snap, default on non-finite/wrong type), booleans, dynamic validators (`palette::ui_group`, `batch::TARGETS`, `shortcuts::sanitize_overrides`, paths, accent RGB), and `background_image` / `background_mode` cross-field invariants; verify unit tests cover single-field fault isolation, removed choices, wrong types, and numeric clamping via `cargo test -p eqntide-desktop settings`
- [x] 3.2 Implement `Settings::load_or_migrate_in_dir(config_dir, current_version)` in `apps/desktop/src/settings/` handling: (a) renaming legacy `settings.json` to `settings.1.9.0.json` when `settings.1.9.0.json` does not exist, (b) first-launch migration from the highest SemVer valid source file (with fallback to the next valid file if the newest is corrupt, or defaults on fresh install) written atomically to `settings.<current_version>.json`, and (c) same-version schema/value drift reconciliation rewriting `settings.<current_version>.json` once atomically only when `raw_value != merged_value` (zero disk writes when already matching); verify unit tests cover all migration, pre-release -> stable, rollback, corrupt fallback, fresh install, and same-version drift scenarios via `cargo test -p eqntide-desktop settings`

## 4. Desktop Startup Integration and Test/Script Alignment

- [x] 4.1 Wire `apps/desktop/src/app/mod.rs` (and `apps/desktop/src/bootstrap.rs` / `main.rs` where default settings are attached) to initialize preferences via `Settings::load_or_migrate_in_dir` using `eqntide::version::release_version()`, ensuring idle persistence remains untouched when `settings.<version>.json` already matches; verify desktop settings and idle tests pass via `cargo test -p eqntide-desktop batch_settings_tests`
- [x] 4.2 Update `scripts/benchmarks/desktop_idle.py` (if applicable) and any affected desktop/config tests referencing hardcoded `settings.json` filenames so they align with versioned `settings.<version>.json`, verifying `cargo test --workspace --all-targets --locked` passes

## 5. Workspace Verification and Pre-Commit Checks

- [x] 5.1 Run full pre-commit verification suite (`cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --all-targets --locked`, and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`) and confirm zero warnings or failures
