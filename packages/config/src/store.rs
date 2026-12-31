//! JSON persistence for [`LauncherConfig`].

use std::fs;
use std::path::{Path, PathBuf};

use less_error::Result;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::types::LauncherConfig;

/// Reads JSON from `path`; returns `T::default()` when the file does not exist.
///
/// Used by launcher stores (`ConfigStore`, `ProfileStore`) to share file handling.
///
/// # Arguments
///
/// * `path` - Path to the JSON file to read.
///
/// # Returns
///
/// The deserialized value, or `T::default()` when the file is missing; returns an error on
/// I/O or JSON parse failure.
///
/// # Examples
///
/// ```rust,ignore
/// let config: LauncherConfig = read_json_file(Path::new("launcher.json"))?;
/// ```
pub fn read_json_file<T: DeserializeOwned + Default>(path: &Path) -> Result<T> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(T::default()),
        Err(err) => return Err(err.into()),
    };
    Ok(serde_json::from_str(&text)?)
}

/// Writes `value` as pretty JSON to `path`, creating parent directories when needed.
///
/// # Arguments
///
/// * `path` - Destination file path for the JSON output.
/// * `value` - Serializable value to encode as pretty-printed JSON.
///
/// # Returns
///
/// `Ok(())` when the file was written; returns an error on directory creation, serialization or
/// write failure. Nothing is returned on success.
///
/// # Examples
///
/// ```rust,ignore
/// write_json_file(Path::new("launcher.json"), &LauncherConfig::default())?;
/// ```
pub fn write_json_file<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_string_pretty(value)?;
    fs::write(path, text)?;
    Ok(())
}
pub use crate::types::ConfigStore;

impl ConfigStore {
    /// Creates a store backed by the given config file path.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the config file this store reads from and writes to.
    ///
    /// # Returns
    ///
    /// A new [`ConfigStore`] bound to `path`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let store = ConfigStore::new("/tmp/launcher.json");
    /// ```
    pub fn new(path: impl Into<PathBuf>) -> Self {
        ConfigStore { path: path.into() }
    }

    /// Creates a store at `<root>/launcher.json`.
    ///
    /// # Arguments
    ///
    /// * `root` - Root directory containing the `launcher.json` config file.
    ///
    /// # Returns
    ///
    /// A new [`ConfigStore`] bound to `<root>/launcher.json`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let store = ConfigStore::for_root("/tmp/less-launcher");
    /// ```
    pub fn for_root(root: impl AsRef<Path>) -> Self {
        Self::new(root.as_ref().join(crate::config::CONFIG_FILE_NAME))
    }

    /// Config file path.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Borrowed path to the config file backing this store.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let path = store.path();
    /// ```
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Loads the config file.
    ///
    /// Returns [`LauncherConfig::default`] when the file does not exist; JSON/I/O errors are
    /// returned otherwise.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The sanitized [`LauncherConfig`] loaded from disk, or an error when parsing/reading fails.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let config = store.load()?;
    /// ```
    pub fn load(&self) -> Result<LauncherConfig> {
        let mut config: LauncherConfig = read_json_file(&self.path)?;
        config.sanitize();
        Ok(config)
    }

    /// Loads the config, falling back to defaults when the file is missing or invalid.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The loaded [`LauncherConfig`], or [`LauncherConfig::default`] when loading fails.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let config = store.load_or_default();
    /// ```
    pub fn load_or_default(&self) -> LauncherConfig {
        self.load().unwrap_or_default()
    }

    /// Writes the config as pretty JSON, creating parent directories when needed.
    ///
    /// # Arguments
    ///
    /// * `config` - Launcher configuration to serialize and persist.
    ///
    /// # Returns
    ///
    /// `Ok(())` when the config was written; returns an error on I/O or serialization failure.
    /// Nothing is returned on success.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// store.save(&LauncherConfig::default())?;
    /// ```
    pub fn save(&self, config: &LauncherConfig) -> Result<()> {
        write_json_file(&self.path, config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_path(name: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir()
            .join(format!("less-config-{name}-{}-{unique}", std::process::id()))
            .join("launcher.json")
    }

    #[test]
    fn missing_file_returns_default_config() {
        let store = ConfigStore::new(temp_path("missing"));
        assert_eq!(store.load().unwrap(), LauncherConfig::default());
        assert_eq!(store.load_or_default(), LauncherConfig::default());
    }

    #[test]
    fn saves_and_loads_roundtrip() {
        let path = temp_path("roundtrip");
        let store = ConfigStore::new(&path);
        let mut config = LauncherConfig::default();
        config.set_lang(less_i18n::Lang::En);
        config.java_path = Some("/opt/java/bin/java".into());
        config.default_ram_gb = 10;
        store.save(&config).unwrap();
        assert!(path.exists());
        assert_eq!(store.load().unwrap(), config);

        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn partial_json_uses_defaults_and_sanitizes() {
        let path = temp_path("partial");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, r#"{ "language": "en", "default_ram_gb": 200, "width": 0 }"#).unwrap();
        let store = ConfigStore::new(&path);
        let config = store.load().unwrap();
        assert_eq!(config.lang(), less_i18n::Lang::En);
        assert_eq!(config.default_ram_gb, less_core::MAX_RAM_GB);
        assert_eq!(config.width, 1280);
        assert_eq!(config.height, 720);
        assert_eq!(config.java_path, LauncherConfig::default().java_path);

        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn invalid_json_errors_but_load_or_default_falls_back() {
        let path = temp_path("invalid");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "{ not json").unwrap();
        let store = ConfigStore::new(&path);
        assert!(store.load().is_err());
        assert_eq!(store.load_or_default(), LauncherConfig::default());

        let _ = fs::remove_dir_all(path.parent().unwrap());
    }
}
