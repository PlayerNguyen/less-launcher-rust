use std::fs;
use std::path::{Path, PathBuf};

use less_error::{Error, Result};
use less_paths::{AppPaths, safe_join};

use super::COMPLETE_MARKER;

/// Detected major version of an explicit Java executable, if metadata exposes it.
///
/// Follows symlinks (for example `/usr/bin/java` -> `/usr/lib/jvm/java-21/bin/java`) so the
/// required major version check sees the real runtime's `release` file or path name.
///
/// # Arguments
///
/// * `path` - Path to the Java executable to inspect.
///
/// # Returns
///
/// `Some(u32)` with the detected Java major version, or `None` when no version can be determined.
///
/// # Examples
///
/// ```rust,ignore
/// let major = java_major_for_executable(Path::new("/usr/bin/java"));
/// ```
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

/// Searches a directory tree for a Java executable and returns the shallowest match.
///
/// # Arguments
///
/// * `dir` - Root directory to search recursively for a `bin/<java>` executable.
///
/// # Returns
///
/// The path to the best matching Java executable, or `None` when none is found.
///
/// # Examples
///
/// ```rust,ignore
/// let java = find_java_in_dir(&install_dir);
/// ```
pub(super) fn find_java_in_dir(dir: &Path) -> Option<PathBuf> {
    let executable = less_jre::java_executable_name();
    let mut found = Vec::new();
    collect_java_executables(dir, 0, executable, &mut found);
    found.sort_by_key(|path| (path.components().count(), path.to_path_buf()));
    found.into_iter().next()
}

/// Recursively collects Java executable paths under a directory up to a depth limit.
///
/// # Arguments
///
/// * `dir` - Directory to scan.
/// * `depth` - Current recursion depth, used to stop past the maximum allowed depth.
/// * `executable` - Expected executable file name (for example `java` or `java.exe`).
/// * `out` - Accumulator vector that receives every matching executable path.
///
/// # Returns
///
/// Nothing is returned; matching paths are appended to `out`.
///
/// # Examples
///
/// ```rust,ignore
/// let mut found = Vec::new();
/// collect_java_executables(dir, 0, "java", &mut found);
/// ```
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

/// Locates an already installed runtime component whose installation marker is complete.
///
/// # Arguments
///
/// * `paths` - Application paths used to resolve the runtime directory.
/// * `component` - Runtime component directory name under the runtime directory.
///
/// # Returns
///
/// The path to the installed Java executable for the component, or `None` when the component is
/// missing, incomplete, or contains no executable.
///
/// # Examples
///
/// ```rust,ignore
/// let existing = existing_component_runtime(&paths, "java-runtime-gamma");
/// ```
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
///
/// # Arguments
///
/// * `path` - Path to the Java executable that should exist as a file.
///
/// # Returns
///
/// `Ok(())` when the path is an existing file, otherwise a `NotFound` error explaining how to
/// configure or install Java. Nothing else is returned.
///
/// # Examples
///
/// ```rust,ignore
/// ensure_java_executable(Path::new("/usr/bin/java"))?;
/// ```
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
