use std::path::PathBuf;

use less_error::{Error, Result};

use super::APP_DIR_NAME;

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
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The [`AppPlatform`] matching the compile-time target OS.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let platform = AppPlatform::current();
    /// ```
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
///
/// # Arguments
///
/// * `platform` - Target operating system family selecting the directory convention.
/// * `env` - Lookup closure returning environment variable values by name.
///
/// # Returns
///
/// The `<app data>/LessLauncher` path, or [`Error::NotFound`] when required variables are absent.
///
/// # Examples
///
/// ```rust,ignore
/// let dir = resolve_app_data_dir(AppPlatform::Linux, |key| match key {
///     "HOME" => Some("/home/player".into()),
///     _ => None,
/// })?;
/// ```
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
