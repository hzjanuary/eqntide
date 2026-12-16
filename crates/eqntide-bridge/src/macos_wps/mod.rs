//! Per-login macOS WPS integration.
//!
//! Existing WPS profile -> validate registrations -> stage payloads -> commit or restore.

mod registration;
mod transaction;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const PROFILES: [&str; 2] = [
    "Library/Containers/com.kingsoft.wpsoffice.mac/Data/Library/Application Support/Kingsoft/wps",
    "Library/Application Support/Kingsoft/wps",
];
const MAIN: &[Addin] = &[
    Addin {
        host: "wps",
        name: "EqnTide",
        source: "wps-docs",
    },
    Addin {
        host: "wpp",
        name: "EqnTideSlides",
        source: "wps-slides",
    },
];
const PROBES: &[Addin] = &[
    Addin {
        host: "wps",
        name: "EqnTideTest",
        source: "wps-probe",
    },
    Addin {
        host: "wpp",
        name: "EqnTideSlidesTest",
        source: "wps-probe",
    },
];

/// Operations on the current user's WPS registrations.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Refresh both clients when starting a packaged application.
    Startup,
    /// Reinstall both clients after closing WPS.
    Repair,
    /// Register an independent click test in each host.
    Probe,
    /// Unregister the click tests only.
    RemoveProbe,
    /// Unregister all EqnTide components before uninstall.
    Remove,
}

/// Configure detected WPS profiles from the installed bundle, returning the profile count.
pub fn configure(action: Action) -> io::Result<usize> {
    let exe = std::env::current_exe()?;
    let Some(contents) = exe
        .parent()
        .and_then(Path::parent)
        .filter(|dir| dir.ends_with("EqnTide.app/Contents"))
    else {
        if action == Action::Startup {
            return Ok(0);
        }
        return Err(io::Error::other("Run the installed EqnTide CLI"));
    };
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| io::Error::other("Missing HOME"))?;
    #[cfg(unix)]
    if eqntide::config::effective_uid() == 0 {
        return Err(io::Error::other("Run as the WPS user"));
    }
    let data =
        crate::user_data_dir().ok_or_else(|| io::Error::other("Missing user data directory"))?;
    configure_in(&home, &contents.join("Resources"), &data, action)
}

#[derive(Clone, Copy)]
struct Addin {
    host: &'static str,
    name: &'static str,
    source: &'static str,
}

fn configure_in(home: &Path, resources: &Path, data: &Path, action: Action) -> io::Result<usize> {
    let mut count = 0;
    let mut issues = Vec::new();
    for (index, profile) in PROFILES.iter().enumerate() {
        let parent = home.join(profile);
        let result = (|| {
            if !parent.try_exists()? {
                return Ok(());
            }
            if !parent.is_dir()
                || parent.is_symlink()
                || !parent.canonicalize()?.starts_with(home.canonicalize()?)
            {
                return Err(io::Error::other("Unexpected WPS profile location"));
            }
            let base = parent.join("jsaddons");
            if base.is_symlink() {
                return Err(io::Error::other("Unexpected jsaddons symlink"));
            }
            let install = matches!(action, Action::Startup | Action::Repair | Action::Probe);
            if !install && !base.try_exists()? {
                return Ok(());
            }
            if !base.try_exists()? {
                fs::create_dir(&base)?;
            }
            let lock = fs::File::open(&base)?;
            lock.try_lock()
                .map_err(|_| io::Error::other("WPS setup is already running"))?;
            let token = if matches!(action, Action::Startup | Action::Repair) {
                Some(
                    crate::server::load_or_create_bridge_token_in(data)
                        .map_err(io::Error::other)?,
                )
            } else {
                None
            };
            let addins = match action {
                Action::Remove => [MAIN, PROBES].concat(),
                Action::RemoveProbe | Action::Probe => PROBES.to_vec(),
                _ => MAIN.to_vec(),
            };
            let changed = update(
                &base,
                resources,
                &addins,
                install,
                token.as_deref(),
                action == Action::Startup,
            )?;
            if !changed && action == Action::Startup {
                return Ok(());
            }
            count += 1;
            Ok::<_, io::Error>(())
        })();
        if let Err(error) = result {
            issues.push(format!(
                "WPS profile {} (Writer/Presentation): {error}",
                index + 1
            ));
        }
    }
    if issues.is_empty() {
        Ok(count)
    } else {
        Err(io::Error::other(issues.join(", ")))
    }
}

fn read_config(path: &Path, default: &str) -> io::Result<String> {
    if path.is_symlink() {
        return Err(io::Error::other("Refusing linked WPS registration"));
    }
    match fs::read_to_string(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(default.to_owned()),
        result => result,
    }
}

fn update(
    base: &Path,
    resources: &Path,
    addins: &[Addin],
    install: bool,
    token: Option<&str>,
    startup: bool,
) -> io::Result<bool> {
    let publish = read_config(&base.join("publish.xml"), "<jsplugins/>")?;
    let auth = read_config(&base.join("authaddin.json"), "{}")?;
    let xml = registration::publish(&publish, addins, install)?;
    let json = registration::auth(&auth, addins, install, startup)?;
    let mut changes = transaction::Changes::new(base)?;
    for addin in addins {
        changes.payload(addin, install.then(|| resources.join(addin.source)), token)?;
    }
    for (name, original, updated) in [
        ("publish.xml", publish, xml),
        ("authaddin.json", auth, json),
    ] {
        if updated != original {
            changes.config(name, &updated)?;
        }
    }
    changes.commit()
}

#[cfg(all(test, unix))]
mod tests;
