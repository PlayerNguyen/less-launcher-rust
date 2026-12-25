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

/// Folder name created inside the platform app data directory.
pub const APP_DIR_NAME: &str = "LessLauncher";

/// Environment variable overriding the resolved app data directory.
pub const APP_DATA_DIR_ENV: &str = "LESS_LAUNCHER_DATA_DIR";

/// Operating system family used when resolving the app data directory.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AppPlatform {
    /// Microsoft Windows (`%APPDATA%\LessLauncher`).
    Windows,
    /// Apple macOS (`~/Library/Application Support/LessLauncher`).
    MacOs,
    /// Linux and other Unix systems (`$XDG_DATA_HOME/LessLauncher` or
    /// `~/.local/share/LessLauncher`).
    Linux,
}

impl AppPlatform {
    /// Operating system family this crate was compiled for.
    pub const fn current() -> Self {
        if cfg!(target_os = "windows") {
            AppPlatform::Windows
        } else if cfg!(target_os = "macos") {
            AppPlatform::MacOs
        } else {
            AppPlatform::Linux
        }
    }
}

/// Resolves `<app data>/LessLauncher` for `platform` using environment variables from `env`.
///
/// Returns [`Error::NotFound`] when the required environment variable (`APPDATA`/`USERPROFILE`,
/// `HOME`, or `XDG_DATA_HOME`/`HOME`) is missing or empty.
pub fn resolve_app_data_dir(
    platform: AppPlatform,
    env: impl Fn(&str) -> Option<String>,
) -> Result<PathBuf> {
    let non_empty = |key: &str| env(key).filter(|value| !value.trim().is_empty());
    match platform {
        AppPlatform::Windows => {
            if let Some(appdata) = non_empty("APPDATA") {
                return Ok(PathBuf::from(appdata).join(APP_DIR_NAME));
            }
            if let Some(profile) = non_empty("USERPROFILE") {
                return Ok(PathBuf::from(profile)
                    .join("AppData")
                    .join("Roaming")
                    .join(APP_DIR_NAME));
            }
            Err(Error::NotFound(
                "APPDATA or USERPROFILE environment variable".to_string(),
            ))
        }
        AppPlatform::MacOs => {
            let home = non_empty("HOME")
                .ok_or_else(|| Error::NotFound("HOME environment variable".to_string()))?;
            Ok(PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join(APP_DIR_NAME))
        }
        AppPlatform::Linux => {
            if let Some(xdg) = non_empty("XDG_DATA_HOME") {
                return Ok(PathBuf::from(xdg).join(APP_DIR_NAME));
            }
            let home = non_empty("HOME").ok_or_else(|| {
                Error::NotFound("HOME or XDG_DATA_HOME environment variable".to_string())
            })?;
            Ok(PathBuf::from(home)
                .join(".local")
                .join("share")
                .join(APP_DIR_NAME))
        }
    }
}

/// Resolves the shared LessLauncher data root, honouring `LESS_LAUNCHER_DATA_DIR` when set.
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
mod tests {
    use super::*;

    fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: std::collections::HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect();
        move |key: &str| map.get(key).cloned()
    }

    #[test]
    fn resolves_platform_directories() {
        assert_eq!(
            resolve_app_data_dir(
                AppPlatform::Windows,
                env(&[("APPDATA", r"C:\Users\Steve\AppData\Roaming")])
            )
            .unwrap(),
            PathBuf::from(r"C:\Users\Steve\AppData\Roaming").join(APP_DIR_NAME)
        );
        assert_eq!(
            resolve_app_data_dir(AppPlatform::MacOs, env(&[("HOME", "/Users/steve")])).unwrap(),
            PathBuf::from("/Users/steve")
                .join("Library")
                .join("Application Support")
                .join(APP_DIR_NAME)
        );
        assert_eq!(
            resolve_app_data_dir(
                AppPlatform::Linux,
                env(&[("XDG_DATA_HOME", "/home/steve/.local/share")])
            )
            .unwrap(),
            PathBuf::from("/home/steve/.local/share").join(APP_DIR_NAME)
        );
        assert_eq!(
            resolve_app_data_dir(AppPlatform::Linux, env(&[("HOME", "/home/steve")])).unwrap(),
            PathBuf::from("/home/steve")
                .join(".local")
                .join("share")
                .join(APP_DIR_NAME)
        );
    }
}
