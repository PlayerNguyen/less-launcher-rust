use std::path::{Component, Path, PathBuf};

use less_error::{Error, Result};

/// Joins `relative` onto `root`, rejecting absolute paths, prefixes, `..` and empty components.
///
/// Also rejects paths whose canonical root would escape `root` (preventing path traversal from
/// malicious version/asset metadata).
///
/// # Arguments
///
/// * `root` - Trusted base directory.
/// * `relative` - Relative path supplied by metadata or callers.
///
/// # Returns
///
/// The joined path inside `root`, or `Error::InvalidInput` for empty, absolute or traversing
/// paths.
///
/// # Examples
///
/// ```rust,ignore
/// let path = safe_join(Path::new("/data/libraries"), "com/example/lib.jar")?;
/// ```
pub fn safe_join(root: &Path, relative: &str) -> Result<PathBuf> {
    if relative.trim().is_empty() {
        return Err(Error::InvalidInput("empty relative path".into()));
    }
    let relative_path = Path::new(relative);
    if relative_path.is_absolute() {
        return Err(Error::InvalidInput(format!(
            "absolute path is not allowed: {relative}"
        )));
    }
    let mut out = root.to_path_buf();
    for component in relative_path.components() {
        match component {
            Component::Normal(part) => out.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(Error::InvalidInput(format!(
                    "path traversal is not allowed: {relative}"
                )));
            }
        }
    }
    if out == root {
        return Err(Error::InvalidInput(format!(
            "path must point inside root: {relative}"
        )));
    }
    Ok(out)
}

/// Validates a single path component (no separators, traversal or empty names).
///
/// # Arguments
///
/// * `value` - Candidate path component such as an instance id or file name.
/// * `what` - Field description included in validation error messages.
///
/// # Returns
///
/// An owned copy of `value`, or `Error::InvalidInput` when it contains separators, NUL or
/// traversal components.
///
/// # Examples
///
/// ```rust,ignore
/// let id = safe_component("vanilla-1", "instance id")?;
/// ```
pub fn safe_component(value: &str, what: &str) -> Result<String> {
    if value.is_empty()
        || value == "."
        || value == ".."
        || value.contains('/')
        || value.contains('\\')
        || value.contains('\0')
    {
        return Err(Error::InvalidInput(format!(
            "invalid {what}: {value:?}"
        )));
    }
    Ok(value.to_string())
}

#[cfg(test)]
#[path = "test_safe_path.rs"]
mod tests;
