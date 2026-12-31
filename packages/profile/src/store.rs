//! JSON persistence for [`ProfileData`].

use std::path::Path;

use less_error::Result;

use crate::types::ProfileData;
pub use crate::types::ProfileStore;

impl ProfileStore {
    /// Creates a store backed by the given `profile.json` path.
    ///
    /// # Arguments
    ///
    /// * `path` - Filesystem path of the profile JSON file.
    ///
    /// # Returns
    ///
    /// A [`ProfileStore`] that reads and writes `path`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let store = ProfileStore::new("/tmp/LessLauncher/profile.json");
    /// ```
    pub fn new(path: impl Into<std::path::PathBuf>) -> Self {
        ProfileStore { path: path.into() }
    }

    /// Creates a store at `<app data>/LessLauncher/profile.json`.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A [`ProfileStore`] pointing at the default app data profile file.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let store = ProfileStore::app_default()?;
    /// ```
    pub fn app_default() -> Result<Self> {
        let dir = less_config::ensure_app_data_dir()?;
        Ok(Self::new(dir.join(crate::paths::PROFILE_FILE_NAME)))
    }

    /// Config file path.
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// The path of the backing `profile.json` file.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let path = store.path();
    /// ```
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Loads the profile file.
    ///
    /// A missing file returns an empty [`ProfileData`]; malformed JSON/I/O errors are propagated.
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// Normalized [`ProfileData`], or a JSON/I/O error.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let data = store.load()?;
    /// ```
    pub fn load(&self) -> Result<ProfileData> {
        let mut data: ProfileData = less_config::read_json_file(&self.path)?;
        data.normalize();
        Ok(data)
    }

    /// Loads the profile file, falling back to empty data on error.
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// Loaded [`ProfileData`], or [`ProfileData::default`] when loading fails.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let data = store.load_or_default();
    /// ```
    pub fn load_or_default(&self) -> ProfileData {
        self.load().unwrap_or_default()
    }

    /// Writes the profile data as pretty JSON, creating parent directories when needed.
    ///
    /// # Arguments
    ///
    /// * `data` - Profile data to persist.
    ///
    /// # Returns
    ///
    /// `Ok(())` on success, otherwise a serialization or I/O error.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// store.save(&data)?;
    /// ```
    pub fn save(&self, data: &ProfileData) -> Result<()> {
        less_config::write_json_file(&self.path, data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Profile;
    use less_core::{Instance, Loader};
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn sample_instance(id: &str, version: &str) -> Instance {
        Instance {
            id: id.into(),
            name: format!("Instance {id}"),
            version: version.into(),
            loader: Loader::Vanilla,
            loader_version: None,
            provider: "vanilla".into(),
            ram_gb: 6,
            playtime_hours: 0.0,
            last_played: String::new(),
            description: String::new(),
            jvm_args: String::new(),
            game_args: String::new(),
        }
    }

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
        data.add_instance(sample_instance("steve-1", "1.21.4")).unwrap();
        data.add_instance(sample_instance("steve-2", "1.20.1")).unwrap();
        data.select_instance("steve-1").unwrap();
        data.set_active("acc-offline-2").unwrap();
        data.add_instance(sample_instance("alex-1", "1.18.2")).unwrap();
        data.set_active("acc-offline-1").unwrap();
        let mut settings = less_core::AppSettings::default();
        settings.java_path = Some("/jdk-21/bin/java".into());
        settings.java_profiles[0].path = Some("/jdk-21/bin/java".into());
        settings.auto_open_console = false;
        data.set_active_settings(settings).unwrap();
        store.save(&data).unwrap();
        assert!(path.exists());
        let loaded = store.load().unwrap();
        assert_eq!(loaded, data);
        let steve = loaded.find("acc-offline-1").unwrap();
        assert_eq!(steve.instances.len(), 2);
        assert_eq!(steve.instances[0].id, "steve-1");
        assert_eq!(steve.selected_instance.as_deref(), Some("steve-1"));
        let alex = loaded.find("acc-offline-2").unwrap();
        assert_eq!(alex.instances.len(), 1);
        assert_eq!(alex.instances[0].id, "alex-1");
        assert_eq!(alex.selected_instance.as_deref(), Some("alex-1"));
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
        assert!(data.profiles[0].instances.is_empty());
        assert_eq!(data.profiles[0].selected_instance, None);
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn saved_instances_with_missing_selection_are_normalized() {
        let path = temp_profile_path("normalize-instances");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            r#"{
                "active": "p1",
                "profiles": [{
                    "id": "p1",
                    "username": "Steve",
                    "selected_instance": "ghost",
                    "instances": [
                        { "id": "i1", "name": "First", "version": "1.21.4" },
                        { "id": "i2", "name": "Second", "version": "1.20.1", "provider": "vanilla" }
                    ]
                }]
            }"#,
        )
        .unwrap();
        let data = ProfileStore::new(&path).load().unwrap();
        let profile = data.active_profile().unwrap();
        assert_eq!(profile.instances.len(), 2);
        assert_eq!(profile.selected_instance.as_deref(), Some("i1"));
        assert_eq!(profile.instances[0].provider, "vanilla");
        assert_eq!(profile.instances[0].loader, Loader::Vanilla);
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }
}
