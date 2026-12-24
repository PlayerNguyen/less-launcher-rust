//! JSON persistence for [`ProfileData`].

use std::path::Path;

use less_error::Result;

use crate::types::ProfileData;
pub use crate::types::ProfileStore;

impl ProfileStore {
    /// Creates a store backed by the given `profile.json` path.
    pub fn new(path: impl Into<std::path::PathBuf>) -> Self {
        ProfileStore { path: path.into() }
    }

    /// Creates a store at `<app data>/LessLauncher/profile.json`.
    pub fn app_default() -> Result<Self> {
        let dir = less_config::ensure_app_data_dir()?;
        Ok(Self::new(dir.join(crate::paths::PROFILE_FILE_NAME)))
    }

    /// Config file path.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Loads the profile file.
    ///
    /// A missing file returns an empty [`ProfileData`]; malformed JSON/I/O errors are propagated.
    pub fn load(&self) -> Result<ProfileData> {
        let mut data: ProfileData = less_config::read_json_file(&self.path)?;
        data.normalize();
        Ok(data)
    }

    /// Loads the profile file, falling back to empty data on error.
    pub fn load_or_default(&self) -> ProfileData {
        self.load().unwrap_or_default()
    }

    /// Writes the profile data as pretty JSON, creating parent directories when needed.
    pub fn save(&self, data: &ProfileData) -> Result<()> {
        less_config::write_json_file(&self.path, data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Profile;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_profile_path(name: &str) -> std::path::PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir()
            .join(format!("less-profile-{name}-{}-{unique}", std::process::id()))
            .join("profile.json")
    }

    #[test]
    fn missing_file_returns_empty_profiles() {
        let store = ProfileStore::new(temp_profile_path("missing"));
        assert_eq!(store.load().unwrap(), ProfileData::default());
        assert!(store.load_or_default().profiles.is_empty());
    }

    #[test]
    fn saves_and_loads_roundtrip_with_profiles() {
        let path = temp_profile_path("roundtrip");
        let store = ProfileStore::new(&path);
        let mut data = ProfileData::default();
        data.upsert(Profile::offline(1, "Steve")).unwrap();
        data.upsert(Profile::offline(2, "Alex")).unwrap();
        data.set_active("acc-offline-2").unwrap();
        let mut settings = less_core::AppSettings::default();
        settings.java_path = Some("/jdk-21/bin/java".into());
        settings.java_profiles[0].path = Some("/jdk-21/bin/java".into());
        settings.auto_open_console = false;
        data.set_active_settings(settings).unwrap();
        store.save(&data).unwrap();
        assert!(path.exists());
        assert_eq!(store.load().unwrap(), data);
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn partial_json_uses_defaults_and_normalizes_active() {
        let path = temp_profile_path("partial");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, r#"{ "active": "ghost", "profiles": [{ "id": "p1", "username": "Steve" }] }"#).unwrap();
        let store = ProfileStore::new(&path);
        let data = store.load().unwrap();
        assert_eq!(data.active.as_deref(), Some("p1"));
        assert_eq!(data.profiles[0].kind, crate::types::ProfileKind::Offline);
        assert_eq!(data.profiles[0].settings.language, "en");
        assert_eq!(data.profiles[0].settings, less_core::AppSettings::default());
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }
}
