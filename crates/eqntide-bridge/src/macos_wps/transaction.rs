//! Stage all changes within the WPS profile. Restore replaced paths on commit errors.

use super::Addin;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const MARKER: &str = ".eqntide-managed";

/// Pending profile edits. Backups remain private to the current user.
pub(super) struct Changes<'a> {
    base: &'a Path,
    scratch: tempfile::TempDir,
    names: Vec<String>,
}

impl<'a> Changes<'a> {
    /// Allocate a private staging area on the profile filesystem.
    pub(super) fn new(base: &'a Path) -> io::Result<Self> {
        let scratch = tempfile::Builder::new()
            .prefix(".eqntide-")
            .tempdir_in(base)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(scratch.path(), fs::Permissions::from_mode(0o700))?;
        }
        fs::create_dir(scratch.path().join("old"))?;
        Ok(Self {
            base,
            scratch,
            names: Vec::new(),
        })
    }

    /// Prepare a physical versioned directory or retire an owned installation.
    pub(super) fn payload(
        &mut self,
        addin: &Addin,
        source: Option<PathBuf>,
        token: Option<&str>,
    ) -> io::Result<()> {
        let name = format!("{}_1.0.0", addin.name);
        let target = self.base.join(&name);
        if target.is_symlink() {
            if fs::read_link(&target)? != Path::new(addin.name) {
                return Err(io::Error::other(format!("Unexpected link for {name}")));
            }
        } else if target.try_exists()? && !owned(&target, addin) {
            return Err(io::Error::other(format!("Unrecognized directory {name}")));
        }
        if let Some(source) = source {
            let staged = self.scratch.path().join(&name);
            for required in ["index.html", "main.js", "ribbon.xml"] {
                if !source.join(required).is_file() {
                    return Err(io::Error::other(format!(
                        "Missing {} {required}",
                        addin.source
                    )));
                }
            }
            copy_tree(&source, &staged)?;
            fs::write(staged.join(MARKER), addin.name)?;
            if let Some(token) = token {
                let mut file = tempfile::NamedTempFile::new_in(&staged)?;
                writeln!(
                    file,
                    "window.EQNTIDE_BRIDGE_TOKEN = {};",
                    serde_json::to_string(token)?
                )?;
                file.persist(staged.join("bridge-token.js"))
                    .map_err(|err| err.error)?;
            }
            if !target.is_symlink() && identical(&staged, &target)? {
                return Ok(());
            }
        } else if !target.is_symlink() && !target.try_exists()? {
            return Ok(());
        }
        self.names.push(name);
        Ok(())
    }

    /// Stage an already validated registration file.
    pub(super) fn config(&mut self, name: &str, contents: &str) -> io::Result<()> {
        let mut staged = tempfile::NamedTempFile::new_in(self.scratch.path())?;
        staged.write_all(contents.as_bytes())?;
        staged
            .persist(self.scratch.path().join(name))
            .map_err(|err| err.error)?;
        self.names.push(name.to_owned());
        Ok(())
    }

    /// Move completed payloads into place before publishing their registration.
    pub(super) fn commit(self) -> io::Result<bool> {
        let mut applied = Vec::new();
        for name in &self.names {
            let target = self.base.join(name);
            let backup = self.scratch.path().join("old").join(name);
            let staged = self.scratch.path().join(name);
            let result = (|| {
                if target.is_symlink() || target.try_exists()? {
                    fs::rename(&target, &backup)?;
                }
                applied.push((target.clone(), backup, staged.clone()));
                if staged.try_exists()? {
                    fs::rename(&staged, &target)?;
                }
                Ok::<_, io::Error>(())
            })();
            if let Err(error) = result {
                for (target, backup, staged) in applied.into_iter().rev() {
                    let restored = (|| {
                        if target.is_symlink() || target.try_exists()? {
                            fs::rename(&target, staged)?;
                        }
                        if backup.is_symlink() || backup.try_exists()? {
                            fs::rename(backup, target)?;
                        }
                        Ok::<_, io::Error>(())
                    })();
                    if restored.is_err() {
                        let saved = self.scratch.keep();
                        return Err(io::Error::other(format!(
                            "WPS rollback interrupted. Backups at {}",
                            saved.display()
                        )));
                    }
                }
                return Err(error);
            }
        }
        Ok(!applied.is_empty())
    }
}

fn owned(path: &Path, addin: &Addin) -> bool {
    if fs::read_to_string(path.join(MARKER)).is_ok_and(|text| text == addin.name) {
        return true;
    }
    // The earlier installer used a versioned symlink or a copy of the same files.
    addin.source != "wps-probe"
        && fs::read_to_string(path.join("ribbon.xml")).is_ok_and(|raw| raw.contains("TabEqnTide"))
        && fs::read_to_string(path.join("main.js"))
            .is_ok_and(|raw| raw.contains("EqnTideModules.register"))
}

fn copy_tree(source: &Path, target: &Path) -> io::Result<()> {
    fs::create_dir(target)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(target, fs::Permissions::from_mode(0o700))?;
    }
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let destination = target.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &destination)?;
        } else if entry.file_type()?.is_file() {
            fs::copy(entry.path(), destination)?;
        } else {
            return Err(io::Error::other("Unexpected WPS resource type"));
        }
    }
    Ok(())
}

fn identical(staged: &Path, installed: &Path) -> io::Result<bool> {
    if !installed.is_dir() || installed.is_symlink() {
        return Ok(false);
    }
    for entry in fs::read_dir(staged)? {
        let entry = entry?;
        let other = installed.join(entry.file_name());
        if other.is_symlink() {
            return Ok(false);
        }
        if entry.file_type()?.is_dir() {
            if !identical(&entry.path(), &other)? {
                return Ok(false);
            }
        } else if !other.is_file() || fs::read(entry.path())? != fs::read(other)? {
            return Ok(false);
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rollback_restores_already_replaced_files() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::write(root.join("publish.xml"), "initial").unwrap();
        let mut changes = Changes::new(root).unwrap();
        changes.config("publish.xml", "replacement").unwrap();
        changes.config("authaddin.json", "{}").unwrap();
        fs::create_dir(changes.scratch.path().join("old/authaddin.json")).unwrap();
        fs::write(root.join("authaddin.json"), "original").unwrap();
        assert!(changes.commit().is_err());
        assert_eq!(
            fs::read_to_string(root.join("publish.xml")).unwrap(),
            "initial"
        );
        assert_eq!(
            fs::read_to_string(root.join("authaddin.json")).unwrap(),
            "original"
        );
    }
}
