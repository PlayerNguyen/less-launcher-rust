use std::fs;
use std::path::{Path, PathBuf};

use less_error::{Error, Result};
use less_paths::{AppPaths, safe_join};

use super::COMPLETE_MARKER;

/// Detected major version of an explicit Java executable, if metadata exposes it.
///
/// Follows symlinks (for example `/usr/bin/java` -> `/usr/lib/jvm/java-21/bin/java`) so the
/// required major version check sees the real runtime's `release` file or path name.
pub(super) fn java_major_for_executable(path: &Path) -> Option<u32> {
    let candidates = [
        path.to_path_buf(),
        std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf()),
    ];
    for candidate in candidates {
        if let Some(home) = candidate.parent().and_then(Path::parent)
            && let Some(major) =
                less_jre::inspect_java_home(home).and_then(|installation| installation.major)
        {
            return Some(major);
        }
    }
    None
}

pub(super) fn find_java_in_dir(dir: &Path) -> Option<PathBuf> {
    let executable = less_jre::java_executable_name();
    let mut found = Vec::new();
    collect_java_executables(dir, 0, executable, &mut found);
    found.sort_by_key(|path| (path.components().count(), path.to_path_buf()));
    found.into_iter().next()
}

fn collect_java_executables(dir: &Path, depth: usize, executable: &str, out: &mut Vec<PathBuf>) {
    if depth > 8 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            collect_java_executables(&path, depth + 1, executable, out);
        } else if file_type.is_file() || file_type.is_symlink() {
            let parent_is_bin = path
                .parent()
                .and_then(Path::file_name)
                .is_some_and(|name| name == "bin");
            let name_matches = path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name == executable);
            if parent_is_bin && name_matches && path.is_file() {
                out.push(path);
            }
        }
    }
}

pub(super) fn existing_component_runtime(
    paths: &AppPaths,
    component: &str,
) -> Option<PathBuf> {
    let install_dir = safe_join(&paths.runtime_dir(), component).ok()?;
    if !install_dir.join(COMPLETE_MARKER).is_file() {
        return None;
    }
    find_java_in_dir(&install_dir)
}

/// Checks that a Java executable exists, returning a clear error when missing.
pub fn ensure_java_executable(path: &Path) -> Result<()> {
    if path.is_file() {
        Ok(())
    } else {
        Err(Error::NotFound(format!(
            "Java executable {} (set it in Settings or download a runtime)",
            path.display()
        )))
    }
}
