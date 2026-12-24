//! Cross-platform app data directory resolution and config bootstrapping.
//!
//! Config lives at `<app data>/LessLauncher/launcher.json`:
//! - Windows: `%APPDATA%\LessLauncher\launcher.json` (or `%USERPROFILE%\AppData\Roaming\...`)
//! - macOS: `~/Library/Application Support/LessLauncher/launcher.json`
//! - Linux: `$XDG_DATA_HOME/LessLauncher/launcher.json` (or `~/.local/share/LessLauncher/...`)
//!
//! Set `LESS_LAUNCHER_DATA_DIR` to override the final `LessLauncher` directory (useful for
//! development and tests).

use std::fs;
use std::path::{Path, PathBuf};

use less_error::{Error, Result};

use crate::config::CONFIG_FILE_NAME;
use crate::store::ConfigStore;
use crate::types::{AppPlatform, LauncherConfig};

/// Folder name created inside the platform app data directory.
pub const APP_DIR_NAME: &str = "LessLauncher";

/// Environment variable overriding the resolved app data directory.
pub const APP_DATA_DIR_ENV: &str = "LESS_LAUNCHER_DATA_DIR";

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
            let home = non_empty("HOME")
                .ok_or_else(|| Error::NotFound("HOME or XDG_DATA_HOME environment variable".to_string()))?;
            Ok(PathBuf::from(home)
                .join(".local")
                .join("share")
                .join(APP_DIR_NAME))
        }
    }
}

/// Resolves the app data directory for the current platform, honouring
/// `LESS_LAUNCHER_DATA_DIR` when set.
pub fn app_data_dir() -> Result<PathBuf> {
    if let Some(custom) = std::env::var_os(APP_DATA_DIR_ENV)
        && !custom.is_empty()
    {
        return Ok(PathBuf::from(custom));
    }
    resolve_app_data_dir(AppPlatform::current(), |key| {
        std::env::var(key).ok()
    })
}

/// Returns the app data directory, creating it (and parents) if needed.
pub fn ensure_app_data_dir() -> Result<PathBuf> {
    let dir = app_data_dir()?;
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Ensures `<dir>/launcher.json` exists, creating a default config file when missing.
///
/// Existing config files are loaded (and sanitised) rather than overwritten.
pub fn ensure_config_in(dir: &Path) -> Result<(ConfigStore, LauncherConfig)> {
    fs::create_dir_all(dir)?;
    let store = ConfigStore::new(dir.join(CONFIG_FILE_NAME));
    if !store.path().exists() {
        store.save(&LauncherConfig::default())?;
    }
    let config = store.load()?;
    Ok((store, config))
}

/// Ensures the launcher config exists in the platform app data directory
/// (`<app data>/LessLauncher/launcher.json`) and returns its store plus loaded config.
pub fn ensure_app_config() -> Result<(ConfigStore, LauncherConfig)> {
    let dir = ensure_app_data_dir()?;
    ensure_config_in(&dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect();
        move |key: &str| map.get(key).cloned()
    }

    #[test]
    fn resolves_windows_app_data() {
        let dir = resolve_app_data_dir(
            AppPlatform::Windows,
            env(&[("APPDATA", r"C:\Users\Steve\AppData\Roaming")]),
        )
        .unwrap();
        assert_eq!(
            dir,
            PathBuf::from(r"C:\Users\Steve\AppData\Roaming").join("LessLauncher")
        );

        let fallback = resolve_app_data_dir(
            AppPlatform::Windows,
            env(&[("USERPROFILE", r"C:\Users\Steve")]),
        )
        .unwrap();
        assert_eq!(
            fallback,
            PathBuf::from(r"C:\Users\Steve")
                .join("AppData")
                .join("Roaming")
                .join("LessLauncher")
        );
        assert!(matches!(
            resolve_app_data_dir(AppPlatform::Windows, env(&[])),
            Err(Error::NotFound(_))
        ));
    }

    #[test]
    fn resolves_macos_app_data() {
        let dir = resolve_app_data_dir(
            AppPlatform::MacOs,
            env(&[("HOME", "/Users/steve")]),
        )
        .unwrap();
        assert_eq!(
            dir,
            PathBuf::from("/Users/steve")
                .join("Library")
                .join("Application Support")
                .join("LessLauncher")
        );
        assert!(matches!(
            resolve_app_data_dir(AppPlatform::MacOs, env(&[])),
            Err(Error::NotFound(_))
        ));
    }

    #[test]
    fn resolves_linux_app_data() {
        let xdg = resolve_app_data_dir(
            AppPlatform::Linux,
            env(&[("XDG_DATA_HOME", "/home/steve/.local/share"), ("HOME", "/home/steve")]),
        )
        .unwrap();
        assert_eq!(
            xdg,
            PathBuf::from("/home/steve/.local/share").join("LessLauncher")
        );

        let fallback = resolve_app_data_dir(
            AppPlatform::Linux,
            env(&[("HOME", "/home/steve")]),
        )
        .unwrap();
        assert_eq!(
            fallback,
            PathBuf::from("/home/steve")
                .join(".local")
                .join("share")
                .join("LessLauncher")
        );
        assert!(matches!(
            resolve_app_data_dir(AppPlatform::Linux, env(&[])),
            Err(Error::NotFound(_))
        ));
    }

    #[test]
    fn ensure_config_in_creates_default_and_preserves_existing() {
        let base = std::env::temp_dir().join(format!(
            "less-appdata-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let dir = base.join("LessLauncher");
        let (store, config) = ensure_config_in(&dir).unwrap();
        assert_eq!(store.path(), dir.join(CONFIG_FILE_NAME));
        assert!(store.path().exists());
        assert_eq!(config, LauncherConfig::default());

        let mut custom = config.clone();
        custom.set_lang(less_i18n::Lang::En);
        custom.default_ram_gb = 12;
        store.save(&custom).unwrap();

        let (_, loaded) = ensure_config_in(&dir).unwrap();
        assert_eq!(loaded, custom);
        let _ = fs::remove_dir_all(&base);
    }
}
