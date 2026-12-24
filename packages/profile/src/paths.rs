//! App data resolution for `profile.json`.

use std::fs;
use std::path::{Path, PathBuf};

use less_error::Result;

use crate::types::{ProfileData, ProfileStore};

/// File name of the profile store inside the launcher app data directory.
pub const PROFILE_FILE_NAME: &str = "profile.json";

/// Builds the profile file path inside an app data directory.
pub fn profile_file_in(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join(PROFILE_FILE_NAME)
}

/// Resolves `<app data>/LessLauncher/profile.json` for the current platform without creating it.
pub fn app_profile_path() -> Result<PathBuf> {
    Ok(profile_file_in(&less_config::app_data_dir()?))
}

/// Ensures `<app data>/LessLauncher/profile.json` exists, creating an empty profile file when
/// missing, and returns the store plus loaded data.
pub fn ensure_app_profile() -> Result<(ProfileStore, ProfileData)> {
    let dir = less_config::ensure_app_data_dir()?;
    let store = ProfileStore::new(profile_file_in(&dir));
    if !store.path().exists() {
        store.save(&ProfileData::default())?;
    }
    let data = store.load()?;
    Ok((store, data))
}

/// Ensures `profile.json` exists in `dir` (used by tests and non-default locations).
pub fn ensure_profile_in(dir: &Path) -> Result<(ProfileStore, ProfileData)> {
    fs::create_dir_all(dir)?;
    let store = ProfileStore::new(profile_file_in(dir));
    if !store.path().exists() {
        store.save(&ProfileData::default())?;
    }
    let data = store.load()?;
    Ok((store, data))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Profile;

    #[test]
    fn builds_profile_path_under_app_data() {
        assert_eq!(
            profile_file_in(Path::new("/home/steve/.local/share/LessLauncher")),
            PathBuf::from("/home/steve/.local/share/LessLauncher/profile.json")
        );
    }

    #[test]
    fn ensure_profile_in_creates_empty_file_and_preserves_existing() {
        let base = std::env::temp_dir().join(format!(
            "less-profile-appdata-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let dir = base.join("LessLauncher");
        let (store, data) = ensure_profile_in(&dir).unwrap();
        assert_eq!(store.path(), dir.join("profile.json"));
        assert!(store.path().exists());
        assert!(data.profiles.is_empty());

        let mut saved = data.clone();
        saved.upsert(Profile::offline(1, "Steve")).unwrap();
        store.save(&saved).unwrap();
        let (_, loaded) = ensure_profile_in(&dir).unwrap();
        assert_eq!(loaded, saved);
        let _ = fs::remove_dir_all(&base);
    }
}
