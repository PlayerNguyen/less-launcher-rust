use std::path::{Component, Path, PathBuf};

use less_error::{Error, Result};

/// Validates a zip entry path and returns a safe relative path.
///
/// Rejects absolute paths, drive prefixes, `..`, backslash traversal and NUL bytes. This protects
/// against zip-slip attacks from malicious jars.
///
/// # Arguments
///
/// * `name` - Raw archive entry path from a zip file.
///
/// # Returns
///
/// A normalized relative `PathBuf` safe to join under a destination directory, or an
/// `InvalidInput` error when the path is unsafe or empty.
///
/// # Examples
///
/// ```rust,ignore
/// let relative = validate_entry_path("linux/x64/liblwjgl.so")?;
/// ```
pub fn validate_entry_path(name: &str) -> Result<PathBuf> {
    if name.is_empty() || name.contains('\0') || name.contains('\\') {
        return Err(Error::InvalidInput(format!(
            "unsafe native archive entry: {name:?}"
        )));
    }
    let path = Path::new(name);
    if path.is_absolute() {
        return Err(Error::InvalidInput(format!(
            "absolute native archive entry: {name}"
        )));
    }
    let mut relative = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => relative.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(Error::InvalidInput(format!(
                    "path traversal in native archive entry: {name}"
                )));
            }
        }
    }
    if relative.as_os_str().is_empty() {
        return Err(Error::InvalidInput(format!(
            "empty native archive entry: {name:?}"
        )));
    }
    Ok(relative)
}
