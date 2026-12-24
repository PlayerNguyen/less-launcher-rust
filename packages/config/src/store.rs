//! JSON persistence for [`LauncherConfig`].

use std::fs;
use std::path::{Path, PathBuf};

use less_error::Result;

use crate::types::LauncherConfig;
pub use crate::types::ConfigStore;

impl ConfigStore {
    /// Creates a store backed by the given config file path.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        ConfigStore { path: path.into() }
    }

    /// Creates a store at `<root>/launcher.json`.
    pub fn for_root(root: impl AsRef<Path>) -> Self {
        Self::new(root.as_ref().join(crate::config::CONFIG_FILE_NAME))
    }

    /// Config file path.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Loads the config file.
    ///
    /// Returns [`LauncherConfig::default`] when the file does not exist; JSON/I/O errors are
    /// returned otherwise.
    pub fn load(&self) -> Result<LauncherConfig> {
        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                return Ok(LauncherConfig::default());
            }
            Err(err) => return Err(err.into()),
        };
        let mut config: LauncherConfig = serde_json::from_str(&text)?;
        config.sanitize();
        Ok(config)
    }

    /// Loads the config, falling back to defaults when the file is missing or invalid.
    pub fn load_or_default(&self) -> LauncherConfig {
        self.load().unwrap_or_default()
    }

    /// Writes the config as pretty JSON, creating parent directories when needed.
    pub fn save(&self, config: &LauncherConfig) -> Result<()> {
        if let Some(parent) = self.path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        let text = serde_json::to_string_pretty(config)?;
        fs::write(&self.path, text)?;
        Ok(())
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
        config.java_path = "/opt/java/bin/java".into();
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
