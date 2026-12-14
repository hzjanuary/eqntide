//! Stable application directories and small read-only preference projections.
//!
//! platform identity -> config/data paths
//! active `settings.<version>.json` (or highest prior SemVer / legacy fallback) -> preference
//! invocation override -> settings -> platform default

mod paths;
mod preferences;

pub use paths::{
    config_dir, data_local_dir, default_error_report_dir, discover_versioned_settings_files,
    ensure_private_dir, parse_versioned_settings_filename, resolve_settings_path_for_read,
    resolve_settings_path_for_read_in_dir, settings_filename_for_version, settings_json_path,
    ERROR_REPORTS_DIR_NAME, LEGACY_SETTINGS_FILENAME, LEGACY_SETTINGS_VERSION,
};
#[cfg(unix)]
pub use paths::{effective_uid, ensure_private_dir_with_owner};
pub use preferences::{
    load_error_report_dir_from_settings, load_target_mode_from_settings, load_target_mode_in_dir,
    resolve_error_report_dir, resolve_error_report_dir_in_dir, resolve_error_report_dir_with,
    sanitize_error_report_dir,
};

#[cfg(test)]
mod tests;
