use std::fs;
use std::path::{Path, PathBuf};

use less_error::{Error, Result};

/// Builds the sibling `.old` backup path for an executable or app bundle.
///
/// # Arguments
///
/// * `path` - Original path to derive the backup path from.
///
/// # Returns
///
/// The original path with `.old` appended to its OS string.
///
/// # Examples
///
/// ```rust,ignore
/// let backup = backup_path(Path::new("/Applications/Less Launcher.app"));
/// ```
pub(super) fn backup_path(path: &Path) -> PathBuf {
    let mut value = path.as_os_str().to_os_string();
    value.push(".old");
    PathBuf::from(value)
}

/// Finds the `.app` bundle directory containing `exe`.
///
/// # Arguments
///
/// * `exe` - Executable path inside a macOS application bundle.
///
/// # Returns
///
/// The nearest ancestor directory ending in `.app`, or `Error::NotFound`.
///
/// # Examples
///
/// ```rust,ignore
/// let bundle = find_macos_bundle(&current_exe)?;
/// ```
pub(super) fn find_macos_bundle(exe: &Path) -> Result<PathBuf> {
    for ancestor in exe.ancestors() {
        if ancestor
            .extension()
            .is_some_and(|extension| extension == "app")
        {
            return Ok(ancestor.to_path_buf());
        }
    }
    Err(Error::NotFound(format!(
        "no .app bundle contains {}",
        exe.display()
    )))
}

/// Finds the extracted `.app` directory under `root`.
///
/// # Arguments
///
/// * `root` - Extraction directory to scan for a `.app` directory entry.
///
/// # Returns
///
/// The first top-level `.app` directory found, or `Error::NotFound`/I/O error.
///
/// # Examples
///
/// ```rust,ignore
/// let bundle = find_extracted_app(&staging_dir)?;
/// ```
pub(super) fn find_extracted_app(root: &Path) -> Result<PathBuf> {
    for entry in fs::read_dir(root)? {
        let path = entry?.path();
        if path.is_dir() && path.extension().is_some_and(|extension| extension == "app") {
            return Ok(path);
        }
    }
    Err(Error::NotFound(format!(
        "update archive contains no .app bundle in {}",
        root.display()
    )))
}

/// Moves `source` to `dest`, falling back to a recursive copy across filesystems.
///
/// # Arguments
///
/// * `source` - Existing file or directory to move.
/// * `dest` - Destination path; any existing destination is removed first.
///
/// # Returns
///
/// `Ok(())` once the source was moved or copied to the destination, otherwise an I/O error.
///
/// # Examples
///
/// ```rust,ignore
/// replace_path(&new_bundle, &current_bundle)?;
/// ```
pub(super) fn replace_path(source: &Path, dest: &Path) -> Result<()> {
    if dest.exists() {
        if dest.is_dir() {
            fs::remove_dir_all(dest)?;
        } else {
            fs::remove_file(dest)?;
        }
    }
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    if fs::rename(source, dest).is_err() {
        copy_tree(source, dest)?;
        if source.is_dir() {
            fs::remove_dir_all(source)?;
        } else {
            fs::remove_file(source)?;
        }
    }
    Ok(())
}

/// Recursively copies a file or directory tree to a destination path.
///
/// # Arguments
///
/// * `source` - Source file or directory to copy.
/// * `dest` - Destination path; directories are created as needed.
///
/// # Returns
///
/// `Ok(())` when the whole tree was copied, otherwise an I/O error.
///
/// # Examples
///
/// ```rust,ignore
/// copy_tree(&new_bundle, &current_bundle)?;
/// ```
fn copy_tree(source: &Path, dest: &Path) -> Result<()> {
    if source.is_dir() {
        fs::create_dir_all(dest)?;
        for entry in fs::read_dir(source)? {
            let entry = entry?;
            copy_tree(&entry.path(), &dest.join(entry.file_name()))?;
        }
    } else {
        fs::copy(source, dest)?;
    }
    Ok(())
}
