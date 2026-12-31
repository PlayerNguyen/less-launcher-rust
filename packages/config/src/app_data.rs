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
use std::path::Path;

pub use less_core::{
    APP_DATA_DIR_ENV, APP_DIR_NAME, app_data_dir, ensure_app_data_dir, ensure_app_data_layout,
    resolve_app_data_dir,
};
use less_error::Result;

use crate::config::CONFIG_FILE_NAME;
use crate::store::ConfigStore;
use crate::types::LauncherConfig;

/// Ensures `<dir>/launcher.json` exists, creating a default config file when missing.
///
/// Existing config files are loaded (and sanitised) rather than overwritten.
///
/// # Arguments
///
/// * `dir` - Directory in which `launcher.json` should exist.
///
/// # Returns
///
/// The config store and the loaded launcher config, or an IO/deserialization error.
///
/// # Examples
///
/// ```rust,ignore
/// let (store, config) = ensure_config_in(Path::new("/tmp/LessLauncher"))?;
/// ```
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
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The config store and loaded launcher config, or an error resolving the app data directory or
/// reading/writing the config file.
///
/// # Examples
///
/// ```rust,ignore
/// let (store, config) = ensure_app_config()?;
/// ```
pub fn ensure_app_config() -> Result<(ConfigStore, LauncherConfig)> {
    let dir = ensure_app_data_dir()?;
    ensure_config_in(&dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ensure_config_in_creates_default_and_preserves_existing() {
        let base = std::env::temp_dir().join(format!("less-config-ensure-{}", std::process::id()));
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
