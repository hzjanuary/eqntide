# Design

## Context

See `proposal.md` (Why) for motivation.

Today, EqnTide resolves one unversioned file (`settings.json`) in `crates/eqntide/src/config/paths.rs` and consumes it in three places:
- `apps/desktop/src/settings/mod.rs`: owns the full 20-field `Settings` struct, deserializes via `RawSettings` (`#[serde(default)]`), sanitizes, and writes atomically via `tempfile::NamedTempFile`.
- `crates/eqntide/src/config/preferences.rs`: read-only projection for `error_report_dir` (Desktop, Bridge, CLI) and `target` (Bridge).
- `apps/desktop/src/version.rs` + `apps/desktop/build.rs`: resolves build-tag-aware release version strings (e.g. `1.10.0`, `1.10.0-beta.1`), while `crates/eqntide` currently only exposes `CARGO_PKG_VERSION`.

Because `RawSettings` delegates most fields (`theme`, `zoom`, `batch_target`, `sidebar_collapsed`, `background_accent`, etc.) directly to derived `serde::Deserialize`, any single field with a removed enum variant or incompatible JSON type fails deserialization of the entire file and silently resets all preferences to `Settings::default()`. Furthermore, adding a single preference currently requires edits across six places in `apps/desktop/src/settings/mod.rs`.

Workspace constraints: `#![forbid(unsafe_code)]`, narrow `pub` visibility, no new external dependencies, atomic writes via `tempfile` in the same parent directory, and idle invariance (zero disk writes when settings are unchanged).

## Goals / Non-Goals

**Goals:**
- Use `settings.<version>.json` (full release version, e.g. `settings.1.10.0.json`, `settings.1.10.0-beta.1.json`) as the active preferences file per version, retaining prior version files indefinitely.
- Rename legacy `settings.json` (versions prior to `1.10.0`) to `settings.1.9.0.json` on first desktop startup when `settings.1.9.0.json` does not already exist.
- Perform first-launch migration inside `eqntide-desktop` by picking the highest SemVer 2.0.0 existing settings file as source and merging field-by-field into the new version's schema, written atomically via a sibling temporary file.
- Guarantee single-field fault isolation: an invalid type, removed enum variant, or out-of-range value in one field never resets unrelated valid settings.
- Keep Rust as the single source of truth for schema, defaults, and allowed choices/ranges so adding, renaming, or removing a setting is a minimal, compiler-checked edit.
- Automatically reconcile same-version schema or value drift in place (dev/test without bumping version or manual JSON edits) while preserving zero disk writes during normal/idle launches.
- Keep `eqntide-bridge` and `eqntide-cli` read-only and version-aware via shared `eqntide::config` helpers.

**Non-Goals:**
- Running settings migration inside NSIS, `.deb`, or `.rpm` installer scripts.
- Shipping a separate external JSON schema file alongside binaries.
- Deleting or garbage-collecting historical `settings.<version>.json` files.
- Implementing auto-update download/install mechanics themselves (covered separately; this design ensures settings are ready for auto-update).
- Automatically migrating removed/renamed keys via custom rename tables (strict key intersection: only keys present in both source and current schema are copied, preserving existing `background_image` -> `background_mode` inference).

## Decisions

### 1. Shared release version & SemVer 2.0.0 ordering in `crates/eqntide`
Move build-tag version resolution (`EQNTIDE_BUILD_TAG_RAW` + `CARGO_PKG_VERSION`) and SemVer 2.0.0 parsing/comparison into `crates/eqntide` (`crates/eqntide/build.rs` + `crates/eqntide/src/version.rs`), and have `apps/desktop/src/version.rs` delegate to `eqntide::version`.

- **Why**: Desktop, Bridge, and CLI must agree on the exact `<version>` string (including pre-release suffixes like `1.10.0-beta.1`) and SemVer ordering (`1.9.0 < 1.10.0-beta.1 < 1.10.0-beta.2 < 1.10.0`). String sorting fails on multi-digit minors (`"1.10.0" < "1.9.0"`).
- **SemVer 2.0.0 comparison rules**:
  1. Compare numeric `(major, minor, patch)`.
  2. For equal core version: stable (`None` pre-release) > any pre-release (`Some(...)`).
  3. Between two pre-releases: compare dot-separated identifiers left-to-right (all-digit identifiers numerically; numeric < alphanumeric; alphanumeric ASCII-lexically; shorter prefix < longer).
- **Alternatives considered**:
  - Using clean `X.Y.Z` without pre-release suffix: rejected because `1.10.0-beta.2` and `1.10.0` would share the same file, preventing automatic migration/cleanup when upgrading from pre-release to stable.
  - Adding the external `semver` crate: rejected to avoid adding a dependency when ~70 lines of well-tested Rust already cover strict SemVer 2.0.0 parsing and ordering.

### 2. Versioned filename layout & legacy `settings.json` handling
- Active filename for version `<V>`: `settings.<V>.json` inside `eqntide::config::config_dir()`.
- Filename matching helper in `eqntide::config`: parses `settings.<ver>.json` only when `<ver>` parses as a valid SemVer 2.0.0 version (ignoring unrelated `.json` files, temp files, or invalid version strings).
- Legacy `settings.json`:
  - **Desktop startup**: Before scanning for the newest source file, if `<dir>/settings.json` exists and `<dir>/settings.1.9.0.json` does not exist, rename `settings.json` -> `settings.1.9.0.json`. If `settings.1.9.0.json` already exists, leave it intact (do not overwrite) and ignore legacy `settings.json` as lower priority.
  - **Bridge / CLI (read-only)**: Never rename or write files. Resolve active path by checking `settings.<current_version>.json` first; if missing, scan `<dir>` for the highest SemVer `settings.<ver>.json` (treating unrenamed `settings.json` as virtual `1.9.0` with lower tie-break priority than an explicit `settings.1.9.0.json`).
- **Alternatives considered**:
  - Keeping a single `settings.json` plus `settings.json.<version>.bak`: rejected in favor of `settings.<version>.json` so every version naturally owns its snapshot without `.bak` bookkeeping and rollbacks immediately read their matching version file.
  - Leaving `settings.json` unrenamed on disk: rejected per user preference for directory clarity (`settings.1.9.0.json`, `settings.1.10.0.json`, ...).

### 3. Single-source-of-truth per-field merge engine in Rust
Replace `RawSettings` and whole-struct serde deserialization in `apps/desktop/src/settings/mod.rs` with a single declarative settings table (`settings_schema` / per-field merge helpers) operating directly on `serde_json::Map<String, serde_json::Value>`:

```text
  raw_object: Map<String, Value>
       |
       +-- For each field declared in current Settings schema:
       |     * Not present in raw_object -> current default
       |     * Present in raw_object:
       |         - Enum / discrete choice (ThemeMode, BackgroundMode, StartupFocus, OutputTarget):
       |             serde_json::from_value::<T>(val).unwrap_or_default()
       |         - Finite numeric range (zoom, font_pt, batch_font_pt, latex_font_pt,
       |           background_opacity, canvas_opacity):
       |             if finite f64/f32 -> clamp to RANGE + snap step; else -> default
       |         - Boolean:
       |             val.as_bool().unwrap_or(default)
       |         - Dynamic catalog / path / RGB:
       |             category -> palette::ui_group() check else DEFAULT_GROUP
       |             batch_target -> usize < batch::TARGETS.len() else 0
       |             background_image -> sanitize_background_filename() else None
       |             background_accent -> [u8; 3] check else None
       |             error_report_dir -> sanitize_error_report_dir() else None
       |         - Map (palette_shortcuts):
       |             parse object entries individually, then shortcuts::sanitize_overrides()
       |
       +-- Cross-field invariants:
       |     * If background_image is None -> background_mode = Solid, background_accent = None
       |     * If background_image is Some && background_mode omitted in raw_object -> background_mode = Image
       |
       v
  merged: Settings (already sanitized)
```

- **Why**:
  - Enum variants are validated directly by `serde_json::from_value::<T>` per field — adding or removing a variant in `ThemeMode` or `StartupFocus` updates both serialization and migration automatically with zero extra lists to maintain.
  - Numeric ranges reuse the exact `*_RANGE` constants used by Settings UI sliders.
  - Dynamic validators (`palette::ui_group`, `batch::TARGETS`, `shortcuts::sanitize_overrides`) automatically track catalog changes without editing `settings/mod.rs`.
  - Removing a setting from `Settings` automatically causes old keys to be ignored during merge; adding a new setting automatically initializes it to its default.
  - Eliminates `RawSettings` duplication completely.
- **Alternatives considered**:
  - Shipping an external `settings.schema.json`: rejected because it creates two sources of truth, cannot express dynamic Rust rules (`palette::ui_group`, shortcut conflicts, OS path checks), and requires packaging changes across NSIS/DEB/RPM.

### 4. First-launch migration & same-version drift reconciliation
Desktop startup calls a directory-aware loader `Settings::load_or_migrate_in_dir(config_dir, current_version) -> (Settings, PathBuf)`:

1. **Target path**: `target = config_dir.join(format!("settings.{current_version}.json"))`.
2. **Legacy normalization**: If `config_dir.join("settings.json")` exists and `config_dir.join("settings.1.9.0.json")` does not exist, attempt best-effort rename `settings.json` -> `settings.1.9.0.json`.
3. **Case A — `target` already exists (same version)**:
   - Read raw text and parse as `serde_json::Value`.
   - If valid JSON object: merge via `Settings::merge_from_object(&map)`. Compare `raw_value` against `serde_json::to_value(&merged)`:
     - If equal -> **do NOT write to disk** (zero disk writes; inode/mtime untouched for idle invariance).
     - If different (dev/test added/removed/changed a setting without bumping version, or file had out-of-range/invalid field) -> atomically write `merged` to `target` once via sibling `NamedTempFile` + `sync_all` + `persist`.
   - If corrupt JSON or non-object -> fall back to `Settings::default()` and atomically rewrite `target` with clean defaults.
4. **Case B — `target` does not exist yet (first launch of new version `<V>`)**:
   - Scan `config_dir` for all `settings.<ver>.json` with valid SemVer `<ver>` (excluding `current_version`), sorted by SemVer **descending**.
   - Iterate from highest SemVer downward, selecting the first file whose contents parse as a valid JSON object (so if the newest source file is corrupt, migration falls back gracefully to the next newest valid version file; if no valid source file exists—fresh install—start from `Settings::default()`).
   - Merge selected source object into current schema via `Settings::merge_from_object(&map)` (or `Settings::default()` on fresh install).
   - Atomically write merged `Settings` to `target` via sibling `NamedTempFile` + `sync_all` + `persist` (creating `config_dir` if needed).
   - Return `(merged, target)`.

`Settings::load_from_path(path)` remains available for isolated unit tests and direct single-file loading, powered by the exact same `merge_from_object` logic (without mutating disk on read unless drift reconciliation is explicitly invoked).

## Risks / Trade-offs

- **[Risk] Downgrading back to `<= 1.9.0` after `settings.json` was renamed to `settings.1.9.0.json`**: Version `1.9.0` only looks for `settings.json`, so after upgrading to `>= 1.10.0` and downgrading back to `1.9.0`, `1.9.0` would start with defaults unless the user copies `settings.1.9.0.json` back to `settings.json`. -> **Mitigation**: `settings.1.9.0.json` preserves all `1.9.0` data intact on disk, and from `1.10.0` onward every version uses `settings.<version>.json`, making all future rollbacks seamless.
- **[Risk] `serde_json::Value` equality false-positive rewrites on float representation (`2.0` vs `2` or key ordering)**: In `serde_json`, `Map` equality ignores key order, and `2` vs `2.0` in JSON numbers can compare unequal if hand-edited (`Number::from(2)` vs `Number::from_f64(2.0)`). -> **Mitigation**: Even if a hand-edited `"zoom": 2` triggers one normalizing write to `"zoom": 2.0`, every subsequent launch compares identical `Value`s and performs zero writes.
- **[Risk] Existing unit tests or benchmark scripts expecting `settings.json`**: Tests in `apps/desktop/src/app/tests/` and `scripts/benchmarks/desktop_idle.py` reference `settings.json`. -> **Mitigation**: Keep `Settings::load_from_path` / `App::with_settings_path` working for explicit test paths, add dedicated tests for directory-level `load_or_migrate_in_dir`, and update `eqntide::config` / benchmark paths as needed.
- **[Risk] Build-tag rebuild invalidation in `crates/eqntide/build.rs`**: Watching git refs in `crates/eqntide/build.rs` could cause unnecessary recompiles if misconfigured. -> **Mitigation**: Reuse the exact battle-tested `emit_build_tag_env` / `watch_git_refs` logic already proven in `apps/desktop/build.rs`.

## Migration Plan

1. Implement shared version resolution, SemVer 2.0.0 comparator, and versioned settings path discovery in `crates/eqntide`.
2. Wire `crates/eqntide/src/config/preferences.rs` (used by Bridge and CLI) to resolve the active versioned settings file with read-only fallback.
3. Refactor `apps/desktop/src/settings/` to single-source-of-truth per-field merge/validation and add `load_or_migrate_in_dir`.
4. Wire `apps/desktop/src/app/mod.rs` startup to use `load_or_migrate_in_dir` with `eqntide::version::release_version()`.
5. Run full test suite, formatting, clippy, and doc checks across the workspace.

## Open Questions

None — all behavioral and architectural decisions are confirmed.
