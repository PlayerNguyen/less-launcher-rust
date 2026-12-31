//! Shared app data directory resolution for every Less Launcher package.
//!
//! Config, profiles, instances, Minecraft files and Java runtimes all resolve their root through
//! [`app_data_dir`] so there is a single source of truth:
//! - Windows: `%APPDATA%\LessLauncher` (fallback `%USERPROFILE%\AppData\Roaming\LessLauncher`)
//! - macOS: `~/Library/Application Support/LessLauncher`
//! - Linux: `$XDG_DATA_HOME/LessLauncher` (fallback `~/.local/share/LessLauncher`)
//!
//! Setting `LESS_LAUNCHER_DATA_DIR` overrides the final `LessLauncher` directory for development
//! and tests.

use std::fs;
use std::path::{Path, PathBuf};

use less_error::{Error, Result};

mod resolve;
pub use resolve::{AppPlatform, resolve_app_data_dir};

/// Folder name created inside the platform app data directory.
pub const APP_DIR_NAME: &str = "LessLauncher";

/// Environment variable overriding the resolved app data directory.
pub const APP_DATA_DIR_ENV: &str = "LESS_LAUNCHER_DATA_DIR";

/// Resolves the shared LessLauncher data root, honouring `LESS_LAUNCHER_DATA_DIR` when set.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The resolved data directory path, or an error when the platform environment is missing.
///
/// # Examples
///
/// ```rust,ignore
/// let dir = app_data_dir()?;
/// ```
pub fn app_data_dir() -> Result<PathBuf> {
    if let Some(custom) = std::env::var_os(APP_DATA_DIR_ENV)
        && !custom.is_empty()
    {
        return Ok(PathBuf::from(custom));
    }
    resolve_app_data_dir(AppPlatform::current(), |key| std::env::var(key).ok())
}

/// Returns the app data directory, creating it (and parents) if needed and verifying the
/// standard layout is writable.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The writable app data directory path, or an error when creation or the write probe fails.
///
/// # Examples
///
/// ```rust,ignore
/// let dir = ensure_app_data_dir()?;
/// ```
pub fn ensure_app_data_dir() -> Result<PathBuf> {
    let dir = app_data_dir()?;
    fs::create_dir_all(&dir).map_err(|err| {
        Error::Other(format!(
            "Launcher data directory is not writable: {} ({err})",
            dir.display()
        ))
    })?;
    ensure_app_data_layout(&dir)?;
    Ok(dir)
}

/// Creates the standard LessLauncher layout under `root` and verifies it is writable.
///
/// The layout is `versions/`, `libraries/`, `assets/`, `runtime/`, `instances/`, `cache/tmp/`
/// and `logs/`. Errors include the offending path so the UI can show a clear message instead of
/// silently writing somewhere else.
///
/// # Arguments
///
/// * `root` - Root data directory under which the standard layout is created.
///
/// # Returns
///
/// `Ok(())` when every directory exists and a write probe succeeds; otherwise an error naming
/// the unwritable path. Nothing is returned on success.
///
/// # Examples
///
/// ```rust,ignore
/// ensure_app_data_layout(Path::new("/tmp/LessLauncher"))?;
/// ```
pub fn ensure_app_data_layout(root: &Path) -> Result<()> {
    for dir in [
        "versions",
        "libraries",
        "assets",
        "runtime",
        "instances",
        "cache/tmp",
        "logs",
    ] {
        let path = root.join(dir);
        fs::create_dir_all(&path).map_err(|err| {
            Error::Other(format!(
                "Launcher data directory is not writable: {} ({err})",
                path.display()
            ))
        })?;
    }
    let probe = root.join("cache/tmp").join(format!(
        ".write-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0)
    ));
    fs::write(&probe, b"").map_err(|err| {
        Error::Other(format!(
            "Launcher data directory is not writable: {} ({err})",
            root.display()
        ))
    })?;
    let _ = fs::remove_file(&probe);
    Ok(())
}

#[cfg(test)]
#[path = "test_app_data.rs"]
mod tests;
