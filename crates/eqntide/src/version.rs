//! Shared build-tag-aware release version resolution and strict SemVer 2.0.0 ordering.

use std::cmp::Ordering;
use std::fmt;
use std::sync::OnceLock;

static RELEASE_VERSION: OnceLock<String> = OnceLock::new();

/// Parsed SemVer 2.0.0 version (without build metadata) with standard precedence ordering.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SemVer {
    /// Major version component.
    pub major: u64,
    /// Minor version component.
    pub minor: u64,
    /// Patch version component.
    pub patch: u64,
    prerelease: Vec<PrereleaseIdent>,
}

impl SemVer {
    /// Construct a stable SemVer 2.0.0 version without pre-release identifiers.
    pub const fn new(major: u64, minor: u64, patch: u64) -> Self {
        Self {
            major,
            minor,
            patch,
            prerelease: Vec::new(),
        }
    }

    /// Parse a strict SemVer 2.0.0 string (`X.Y.Z` or `X.Y.Z-<prerelease>`, without `v` or `+`).
    pub fn parse(raw: &str) -> Option<Self> {
        if raw.contains('+') {
            return None;
        }
        let (core, suffix) = match raw.split_once('-') {
            Some((core, suffix)) => (core, Some(suffix)),
            None => (raw, None),
        };
        let (major, minor, patch) = parse_core_semver(core)?;
        let prerelease = match suffix {
            Some(text) => parse_prerelease_idents(text)?,
            None => Vec::new(),
        };
        Some(Self {
            major,
            minor,
            patch,
            prerelease,
        })
    }

    /// Return the `(major, minor, patch)` core version tuple.
    pub const fn core(&self) -> (u64, u64, u64) {
        (self.major, self.minor, self.patch)
    }

    /// Return `true` when this version has pre-release identifiers.
    pub fn is_prerelease(&self) -> bool {
        !self.prerelease.is_empty()
    }
}

impl Ord for SemVer {
    fn cmp(&self, other: &Self) -> Ordering {
        self.core().cmp(&other.core()).then_with(|| {
            match (self.prerelease.is_empty(), other.prerelease.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => self.prerelease.cmp(&other.prerelease),
            }
        })
    }
}

impl PartialOrd for SemVer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for SemVer {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if !self.prerelease.is_empty() {
            formatter.write_str("-")?;
            for (index, ident) in self.prerelease.iter().enumerate() {
                if index > 0 {
                    formatter.write_str(".")?;
                }
                fmt::Display::fmt(ident, formatter)?;
            }
        }
        Ok(())
    }
}

/// Return the effective release version, including any matching pre-release build tag suffix.
pub fn release_version() -> &'static str {
    RELEASE_VERSION
        .get_or_init(|| {
            resolve_release_version(env!("CARGO_PKG_VERSION"), env!("EQNTIDE_BUILD_TAG_RAW"))
        })
        .as_str()
}

/// Parse a strict `X.Y.Z` (or `vX.Y.Z`) stable SemVer tuple, rejecting pre-release or build metadata.
pub fn parse_stable_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let without_v = strip_v_prefix(raw.trim());
    let parsed = SemVer::parse(without_v)?;
    if parsed.is_prerelease() {
        return None;
    }
    Some(parsed.core())
}

/// Parse a running application version (`X.Y.Z` or `X.Y.Z-<prerelease>`) into `((major, minor, patch), is_prerelease)`.
pub fn parse_running_version(raw: &str) -> Option<((u64, u64, u64), bool)> {
    let without_v = strip_v_prefix(raw.trim());
    let parsed = SemVer::parse(without_v)?;
    Some((parsed.core(), parsed.is_prerelease()))
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum PrereleaseIdent {
    Numeric(u64),
    Alphanumeric(String),
}

impl Ord for PrereleaseIdent {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Numeric(lhs), Self::Numeric(rhs)) => lhs.cmp(rhs),
            (Self::Numeric(_), Self::Alphanumeric(_)) => Ordering::Less,
            (Self::Alphanumeric(_), Self::Numeric(_)) => Ordering::Greater,
            (Self::Alphanumeric(lhs), Self::Alphanumeric(rhs)) => lhs.cmp(rhs),
        }
    }
}

impl PartialOrd for PrereleaseIdent {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for PrereleaseIdent {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Numeric(number) => write!(formatter, "{number}"),
            Self::Alphanumeric(text) => formatter.write_str(text),
        }
    }
}

fn resolve_release_version(pkg_version: &str, raw_tag: &str) -> String {
    let candidate = strip_v_prefix(raw_tag.trim());
    if let Some((core, _)) = candidate.split_once('-') {
        if core == pkg_version && SemVer::parse(candidate).is_some() {
            return candidate.to_owned();
        }
    }
    pkg_version.to_owned()
}

fn strip_v_prefix(raw: &str) -> &str {
    raw.strip_prefix('v')
        .or_else(|| raw.strip_prefix('V'))
        .unwrap_or(raw)
}

fn parse_core_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let mut parts = raw.split('.');
    let major = parse_strict_u64(parts.next()?)?;
    let minor = parse_strict_u64(parts.next()?)?;
    let patch = parse_strict_u64(parts.next()?)?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

fn parse_prerelease_idents(suffix: &str) -> Option<Vec<PrereleaseIdent>> {
    if suffix.is_empty() {
        return None;
    }
    let mut idents = Vec::new();
    for raw_ident in suffix.split('.') {
        idents.push(parse_prerelease_ident(raw_ident)?);
    }
    Some(idents)
}

fn parse_prerelease_ident(ident: &str) -> Option<PrereleaseIdent> {
    if ident.is_empty()
        || !ident
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    {
        return None;
    }
    if ident.bytes().all(|byte| byte.is_ascii_digit()) {
        if ident.len() > 1 && ident.starts_with('0') {
            return None;
        }
        return ident.parse::<u64>().ok().map(PrereleaseIdent::Numeric);
    }
    Some(PrereleaseIdent::Alphanumeric(ident.to_owned()))
}

fn parse_strict_u64(part: &str) -> Option<u64> {
    if part.is_empty()
        || !part.bytes().all(|byte| byte.is_ascii_digit())
        || (part.len() > 1 && part.starts_with('0'))
    {
        return None;
    }
    part.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_release_version_accepts_matching_prerelease_tags() {
        assert_eq!(
            resolve_release_version("0.12.0", "v0.12.0-beta.1"),
            "0.12.0-beta.1"
        );
        assert_eq!(
            resolve_release_version("0.12.0", "V0.12.0-rc.2"),
            "0.12.0-rc.2"
        );
        assert_eq!(
            resolve_release_version("0.12.0", " 0.12.0-alpha-1.0 "),
            "0.12.0-alpha-1.0"
        );
        assert_eq!(resolve_release_version("0.12.0", "v0.12.0"), "0.12.0");
    }

    #[test]
    fn resolve_release_version_falls_back_on_mismatch_non_version_or_invalid_suffix() {
        for candidate in [
            "",
            "main",
            "refs/heads/main",
            "v0.11.0-beta.1",
            "v0.12.1",
            "v0.12.0-",
            "v0.12.0-.beta",
            "v0.12.0-beta.",
            "v0.12.0-beta..1",
            "v0.12.0-beta 1",
            "v0.12.0-beta+meta",
            "v0.12.0-01",
        ] {
            assert_eq!(
                resolve_release_version("0.12.0", candidate),
                "0.12.0",
                "candidate '{candidate}' should fall back to crate version"
            );
        }
    }

    #[test]
    fn semver_ordering_follows_semver_2_precedence_rules() {
        let ordered = [
            "1.9.0",
            "1.10.0-1",
            "1.10.0-alpha",
            "1.10.0-alpha.1",
            "1.10.0-alpha.beta",
            "1.10.0-beta",
            "1.10.0-beta.1",
            "1.10.0-beta.2",
            "1.10.0-beta.10",
            "1.10.0-rc.1",
            "1.10.0",
            "1.11.0",
            "2.0.0",
        ];
        let parsed: Vec<SemVer> = ordered
            .iter()
            .map(|raw| SemVer::parse(raw).unwrap_or_else(|| panic!("valid semver: {raw}")))
            .collect();
        for pair in parsed.windows(2) {
            assert!(pair[0] < pair[1], "expected {} < {}", pair[0], pair[1]);
        }
        assert_eq!(SemVer::parse("1.10.0").unwrap().to_string(), "1.10.0");
        assert_eq!(
            SemVer::parse("1.10.0-beta.2").unwrap().to_string(),
            "1.10.0-beta.2"
        );
    }

    #[test]
    fn semver_parse_rejects_invalid_and_leading_zero_versions() {
        for invalid in [
            "",
            "1.9",
            "1.9.0.1",
            "v1.9.0",
            " 1.9.0",
            "01.9.0",
            "1.09.0",
            "1.9.00",
            "1.9.0-",
            "1.9.0-beta.01",
            "1.9.0+build.1",
            "1.9.0-beta+meta",
        ] {
            assert_eq!(
                SemVer::parse(invalid),
                None,
                "expected '{invalid}' to be rejected"
            );
        }
    }

    #[test]
    fn parse_running_version_distinguishes_stable_and_prerelease() {
        assert_eq!(parse_running_version("0.12.0"), Some(((0, 12, 0), false)));
        assert_eq!(
            parse_running_version("0.12.0-beta.1"),
            Some(((0, 12, 0), true))
        );
        assert_eq!(parse_running_version("0.12.0-"), None);
        assert_eq!(parse_running_version("0.12.0+meta"), None);
    }

    #[test]
    fn compiled_release_version_always_starts_with_crate_version() {
        assert!(release_version().starts_with(env!("CARGO_PKG_VERSION")));
    }
}
