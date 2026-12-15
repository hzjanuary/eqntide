//! Host capability detection for authenticated bridge queries.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use super::super::protocol::HostCapabilitiesResponse;

const CAPABILITY_CACHE_TTL: Duration = Duration::from_secs(60);
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Return cached host capabilities for `GET /host/capabilities`.
pub(super) fn detect_host_capabilities() -> HostCapabilitiesResponse {
    HostCapabilitiesResponse {
        mathtype_ole_installed: cached_mathtype_ole_installed(),
    }
}

struct CachedCapability {
    value: bool,
    checked_at: Instant,
}

fn capability_cache() -> &'static Mutex<Option<CachedCapability>> {
    static CACHE: OnceLock<Mutex<Option<CachedCapability>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}

fn cached_mathtype_ole_installed() -> bool {
    resolve_cached_value(
        capability_cache(),
        Instant::now(),
        CAPABILITY_CACHE_TTL,
        probe_mathtype_ole_installed,
    )
}

fn resolve_cached_value<F>(
    cache: &Mutex<Option<CachedCapability>>,
    now: Instant,
    ttl: Duration,
    probe: F,
) -> bool
where
    F: FnOnce() -> bool,
{
    let mut guard = cache
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(entry) = guard.as_ref() {
        if now.saturating_duration_since(entry.checked_at) < ttl {
            return entry.value;
        }
    }
    let detected = probe();
    *guard = Some(CachedCapability {
        value: detected,
        checked_at: now,
    });
    detected
}

#[cfg(windows)]
fn probe_mathtype_ole_installed() -> bool {
    let system_root = std::env::var_os("SystemRoot").or_else(|| std::env::var_os("SYSTEMROOT"));
    let Some(reg_exe) = resolve_verified_reg_exe(system_root.as_deref()) else {
        return false;
    };
    let Some(clsid_output) = query_reg_default_value(&reg_exe, r"HKCR\Equation.DSMT4\CLSID") else {
        return false;
    };
    let Some(clsid) = parse_reg_default_value(&clsid_output) else {
        return false;
    };
    let trimmed_clsid = clsid.trim();
    if trimmed_clsid.is_empty() {
        return false;
    }
    let server_keys = [
        format!(r"HKCR\CLSID\{trimmed_clsid}\LocalServer32"),
        format!(r"HKCR\CLSID\{trimmed_clsid}\InprocServer32"),
        format!(r"HKCR\WOW6432Node\CLSID\{trimmed_clsid}\LocalServer32"),
        format!(r"HKCR\WOW6432Node\CLSID\{trimmed_clsid}\InprocServer32"),
    ];
    for key in &server_keys {
        if let Some(server_output) = query_reg_default_value(&reg_exe, key) {
            if let Some(raw_command) = parse_reg_default_value(&server_output) {
                if let Some(exe_path) = extract_server_executable_path(&raw_command) {
                    if is_existing_server_executable(&exe_path) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

#[cfg(not(windows))]
fn probe_mathtype_ole_installed() -> bool {
    false
}

#[cfg(windows)]
fn query_reg_default_value(reg_exe: &Path, registry_key: &str) -> Option<String> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};

    let output = Command::new(reg_exe)
        .args(["query", registry_key, "/ve"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg_attr(not(windows), allow(dead_code))]
fn resolve_verified_reg_exe(system_root: Option<&OsStr>) -> Option<PathBuf> {
    let root = PathBuf::from(system_root?);
    if !root.is_absolute() {
        return None;
    }
    let candidate = root.join("System32").join("reg.exe");
    if candidate.is_absolute() && candidate.is_file() {
        Some(candidate)
    } else {
        None
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
fn parse_reg_default_value(stdout: &str) -> Option<String> {
    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        for reg_type in ["REG_SZ", "REG_EXPAND_SZ"] {
            if let Some((prefix, value)) = trimmed.split_once(reg_type) {
                let prefix_trimmed = prefix.trim();
                if prefix_trimmed.eq_ignore_ascii_case("(Default)")
                    || prefix_trimmed.starts_with('(')
                {
                    let cleaned = value.trim();
                    if !cleaned.is_empty() {
                        return Some(cleaned.to_owned());
                    }
                }
            }
        }
    }
    None
}

#[cfg_attr(not(windows), allow(dead_code))]
fn extract_server_executable_path(raw_command: &str) -> Option<String> {
    let trimmed = raw_command.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(after_quote) = trimmed.strip_prefix('"') {
        let end_quote = after_quote.find('"')?;
        let quoted_path = after_quote[..end_quote].trim();
        return (!quoted_path.is_empty()).then(|| quoted_path.to_owned());
    }
    let lower = trimmed.to_ascii_lowercase();
    for ext in [".exe", ".dll", ".ocx"] {
        if let Some(idx) = lower.find(ext) {
            let end = idx + ext.len();
            let boundary_ok = trimmed[end..]
                .chars()
                .next()
                .is_none_or(|ch| ch.is_whitespace() || ch == '/' || ch == '-');
            if boundary_ok {
                let candidate = trimmed[..end].trim();
                if !candidate.is_empty() {
                    return Some(candidate.to_owned());
                }
            }
        }
    }
    let first_token = trimmed.split_whitespace().next()?;
    (!first_token.is_empty()).then(|| first_token.to_owned())
}

#[cfg_attr(not(windows), allow(dead_code))]
fn is_existing_server_executable(candidate: &str) -> bool {
    let path = Path::new(candidate);
    path.is_absolute() && path.is_file()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_non_windows_probe_returns_false() {
        #[cfg(not(windows))]
        assert!(!probe_mathtype_ole_installed());
    }

    #[test]
    fn test_resolve_verified_reg_exe_requires_absolute_existing_file() {
        let temp_dir = tempfile::tempdir().expect("create tempdir");
        let system32 = temp_dir.path().join("System32");
        std::fs::create_dir_all(&system32).expect("create System32");
        assert!(resolve_verified_reg_exe(Some(temp_dir.path().as_os_str())).is_none());
        assert!(resolve_verified_reg_exe(Some(OsStr::new("relative/windows"))).is_none());
        assert!(resolve_verified_reg_exe(None).is_none());

        let reg_path = system32.join("reg.exe");
        std::fs::write(&reg_path, b"stub").expect("write stub reg.exe");
        let resolved =
            resolve_verified_reg_exe(Some(temp_dir.path().as_os_str())).expect("resolve reg.exe");
        assert_eq!(resolved, reg_path);
    }

    #[test]
    fn test_parse_reg_default_value_handles_standard_and_localized_output() {
        let clsid_out = "\r\nHKEY_CLASSES_ROOT\\Equation.DSMT4\\CLSID\r\n    (Default)    REG_SZ    {0002CE02-0000-0000-C000-000000000046}\r\n\r\n";
        assert_eq!(
            parse_reg_default_value(clsid_out).as_deref(),
            Some("{0002CE02-0000-0000-C000-000000000046}")
        );

        let server_out = "HKEY_CLASSES_ROOT\\CLSID\\{0002CE02-0000-0000-C000-000000000046}\\LocalServer32\n    (Default)    REG_EXPAND_SZ    \"C:\\Program Files (x86)\\MathType\\MathType.exe\" /automation\n";
        assert_eq!(
            parse_reg_default_value(server_out).as_deref(),
            Some("\"C:\\Program Files (x86)\\MathType\\MathType.exe\" /automation")
        );

        assert!(parse_reg_default_value("ERROR: The system was unable to find the key.").is_none());
    }

    #[test]
    fn test_extract_server_executable_path_handles_quoted_and_unquoted_commands() {
        assert_eq!(
            extract_server_executable_path(
                "\"C:\\Program Files (x86)\\MathType\\MathType.exe\" /automation"
            )
            .as_deref(),
            Some("C:\\Program Files (x86)\\MathType\\MathType.exe")
        );
        assert_eq!(
            extract_server_executable_path("C:\\Program Files\\MathType\\MathType.exe /Embedding")
                .as_deref(),
            Some("C:\\Program Files\\MathType\\MathType.exe")
        );
        assert_eq!(
            extract_server_executable_path("C:\\MathType\\MTServer.dll").as_deref(),
            Some("C:\\MathType\\MTServer.dll")
        );
        assert!(extract_server_executable_path("   ").is_none());
    }

    #[test]
    fn test_is_existing_server_executable_rejects_missing_or_relative_paths() {
        let temp_dir = tempfile::tempdir().expect("create tempdir");
        let existing_file = temp_dir.path().join("MathType.exe");
        let missing_file = temp_dir.path().join("Missing.exe");
        std::fs::write(&existing_file, b"binary").expect("write stub binary");

        assert!(is_existing_server_executable(
            existing_file.to_str().expect("utf8 path")
        ));
        assert!(!is_existing_server_executable(
            missing_file.to_str().expect("utf8 path")
        ));
        assert!(!is_existing_server_executable("MathType.exe"));
    }

    #[test]
    fn test_resolve_cached_value_respects_ttl_and_refreshes_after_expiry() {
        let cache = Mutex::new(None);
        let base_time = Instant::now();
        let mut probe_count = 0usize;

        let first = resolve_cached_value(&cache, base_time, CAPABILITY_CACHE_TTL, || {
            probe_count += 1;
            true
        });
        assert!(first);
        assert_eq!(probe_count, 1);

        let second = resolve_cached_value(
            &cache,
            base_time + Duration::from_secs(30),
            CAPABILITY_CACHE_TTL,
            || {
                probe_count += 1;
                false
            },
        );
        assert!(second);
        assert_eq!(probe_count, 1);

        let third = resolve_cached_value(
            &cache,
            base_time + Duration::from_secs(61),
            CAPABILITY_CACHE_TTL,
            || {
                probe_count += 1;
                false
            },
        );
        assert!(!third);
        assert_eq!(probe_count, 2);
    }
}
