//! Shared recursive `.docx` file discovery helpers for CLI and desktop batching.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Returns `true` when `path` has a `.docx` extension (case-insensitive).
pub fn is_docx_file(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("docx"))
}

/// Recursively collects sorted `.docx` files under `directory`, skipping `~$*` and `.*` entries
/// and breaking directory symlink cycles.
pub fn collect_docx_files_recursive(
    directory: &Path,
    exclude_dir: Option<&Path>,
    output: &mut Vec<PathBuf>,
) -> std::io::Result<()> {
    let mut visited = HashSet::new();
    let mut pending = vec![directory.to_owned()];
    let excluded = exclude_dir.and_then(|path| path.canonicalize().ok());
    while let Some(path) = pending.pop() {
        if path != directory && !path.is_dir() {
            if is_docx_file(&path) && path.is_file() {
                output.push(path);
            }
            continue;
        }
        let canonical = path.canonicalize()?;
        if (path != directory && excluded.as_ref() == Some(&canonical))
            || !visited.insert(canonical)
        {
            continue;
        }
        let entries = std::fs::read_dir(path)?.map(|entry| entry.map(|child| child.path()));
        queue_children(&mut pending, entries, exclude_dir);
    }
    Ok(())
}

fn queue_children(
    pending: &mut Vec<PathBuf>,
    entries: impl Iterator<Item = std::io::Result<PathBuf>>,
    exclude_dir: Option<&Path>,
) {
    // Skip individual unreadable entries and keep sorted depth-first order.
    let start = pending.len();
    pending.extend(
        entries
            .filter_map(Result::ok)
            .filter(|child| !is_ignored_name(child) && Some(child.as_path()) != exclude_dir),
    );
    pending[start..].sort_unstable_by(|left, right| right.cmp(left));
}

fn is_ignored_name(path: &Path) -> bool {
    path.file_name()
        .map(|name| name.to_string_lossy())
        .is_some_and(|name| name.starts_with("~$") || name.starts_with('.'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unreadable_entry_does_not_hide_later_files() {
        let entries = [
            Ok(PathBuf::from("before.docx")),
            Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied)),
            Ok(PathBuf::from("after.docx")),
        ];
        let mut pending = Vec::new();
        queue_children(&mut pending, entries.into_iter(), None);
        assert_eq!(pending.pop(), Some(PathBuf::from("after.docx")));
        assert_eq!(pending.pop(), Some(PathBuf::from("before.docx")));
        assert!(pending.is_empty());
    }

    #[test]
    fn deep_directories_preserve_order_and_exclusions() {
        let root = tempfile::tempdir().unwrap();
        let mut nested = root.path().join("a");
        for _ in 0..65 {
            nested.push("d");
        }
        std::fs::create_dir_all(&nested).unwrap();
        let first = nested.join("first.docx");
        let last = root.path().join("last.docx");
        for file in [&first, &last] {
            std::fs::write(file, b"stub").unwrap();
        }
        let mut found = Vec::new();
        collect_docx_files_recursive(root.path(), None, &mut found).unwrap();
        assert_eq!(found, [first, last.clone()]);
        found.clear();
        collect_docx_files_recursive(root.path(), Some(&nested), &mut found).unwrap();
        assert_eq!(found, [last]);
    }

    #[cfg(unix)]
    #[test]
    fn collect_docx_files_breaks_symlink_cycles_without_stack_overflow() {
        use std::os::unix::fs::symlink;

        let dir = tempfile::tempdir().unwrap();
        let nested = dir.path().join("nested");
        std::fs::create_dir(&nested).unwrap();
        let sample = nested.join("equation.docx");
        std::fs::write(&sample, b"stub").unwrap();
        symlink(dir.path(), nested.join("loop")).unwrap();

        let mut found = Vec::new();
        collect_docx_files_recursive(dir.path(), None, &mut found).unwrap();
        assert_eq!(found, vec![sample]);
    }
}
