//! Profile operations: creation, conversion with `less-core` accounts, switching and per-profile
//! instance directory helpers.

use std::fs;
use std::path::{Path, PathBuf};

use less_core::{Account, AccountKind, AppSettings};
use less_error::{Error, Result};

use crate::types::{Profile, ProfileData, ProfileKind};

impl Profile {
    /// Creates a profile with all fields.
    pub fn new(
        id: impl Into<String>,
        username: impl Into<String>,
        kind: ProfileKind,
        uuid: impl Into<String>,
    ) -> Self {
        Profile {
            id: id.into(),
            username: username.into(),
            kind,
            uuid: uuid.into(),
            instances_dir: None,
            settings: AppSettings::default(),
        }
    }

    /// Creates an offline profile following `Account::offline` conventions.
    pub fn offline(id: u32, username: &str) -> Self {
        let account = Account::offline(id, username);
        Self::from_account(&account)
    }

    /// Builds a profile from a `less-core` account.
    pub fn from_account(account: &Account) -> Self {
        Profile {
            id: account.id.clone(),
            username: account.username.clone(),
            kind: ProfileKind::from_account_kind(account.kind),
            uuid: account.uuid.clone(),
            instances_dir: None,
            settings: AppSettings::default(),
        }
    }

    /// Converts the profile back into a `less-core` account.
    pub fn to_account(&self) -> Account {
        Account {
            id: self.id.clone(),
            username: self.username.clone(),
            kind: self.kind.to_account_kind(),
            uuid: self.uuid.clone(),
        }
    }

    /// Converts a `ProfileKind` (re-export helper).
    pub const fn account_kind(&self) -> AccountKind {
        self.kind.to_account_kind()
    }

    /// Checks that `id` and `username` are non-empty.
    pub fn validate(&self) -> Result<()> {
        if self.id.trim().is_empty() {
            return Err(Error::MissingField("profile id".to_string()));
        }
        if self.username.trim().is_empty() {
            return Err(Error::MissingField("profile username".to_string()));
        }
        Ok(())
    }

    /// Returns this profile's own instances directory under `minecraft_root`:
    /// `<minecraft_root>/instances/<profile id>`.
    ///
    /// TODO: the launcher does not create or use per-profile instances yet; this helper defines
    /// the intended layout.
    pub fn profile_instances_dir(&self, minecraft_root: &Path) -> PathBuf {
        match &self.instances_dir {
            Some(dir) => dir.clone(),
            None => minecraft_root.join("instances").join(&self.id),
        }
    }

    /// Creates the profile's own instances directory if needed.
    ///
    /// TODO: instance management per profile is still pending; only directory creation exists.
    pub fn ensure_instances_dir(&self, minecraft_root: &Path) -> Result<PathBuf> {
        let dir = self.profile_instances_dir(minecraft_root);
        fs::create_dir_all(&dir)?;
        Ok(dir)
    }
}

impl ProfileData {
    /// Returns the active profile, if any.
    pub fn active_profile(&self) -> Option<&Profile> {
        let id = self.active.as_deref()?;
        self.profiles.iter().find(|p| p.id == id)
    }

    /// Finds a profile by id.
    pub fn find(&self, id: &str) -> Option<&Profile> {
        self.profiles.iter().find(|p| p.id == id)
    }

    /// Adds a profile or replaces the existing one with the same id.
    ///
    /// The first profile added becomes active automatically.
    pub fn upsert(&mut self, profile: Profile) -> Result<()> {
        profile.validate()?;
        if let Some(existing) = self.profiles.iter_mut().find(|p| p.id == profile.id) {
            *existing = profile;
        } else {
            self.profiles.push(profile);
        }
        if self.active.is_none() || self.active_profile().is_none() {
            self.active = self.profiles.first().map(|p| p.id.clone());
        }
        Ok(())
    }

    /// Removes a profile by id. If it was active, the first remaining profile becomes active.
    ///
    /// Returns the removed profile or [`Error::NotFound`] when no profile has `id`.
    pub fn remove(&mut self, id: &str) -> Result<Profile> {
        let index = self
            .profiles
            .iter()
            .position(|p| p.id == id)
            .ok_or_else(|| Error::NotFound(format!("profile {id}")))?;
        let removed = self.profiles.remove(index);
        if self.active.as_deref() == Some(id) {
            self.active = self.profiles.first().map(|p| p.id.clone());
        }
        Ok(removed)
    }

    /// Switches the active profile to `id`.
    ///
    /// Returns [`Error::NotFound`] when no profile has `id`.
    pub fn set_active(&mut self, id: &str) -> Result<()> {
        if !self.profiles.iter().any(|p| p.id == id) {
            return Err(Error::NotFound(format!("profile {id}")));
        }
        self.active = Some(id.to_string());
        Ok(())
    }

    /// Returns the active profile's settings, or defaults when no profile is active.
    pub fn active_settings(&self) -> AppSettings {
        self.active_profile()
            .map(|profile| profile.settings.clone())
            .unwrap_or_default()
    }

    /// Replaces the active profile's settings.
    ///
    /// Returns [`Error::NotFound`] when no profile is active or the active id is missing.
    pub fn set_active_settings(&mut self, settings: AppSettings) -> Result<()> {
        let id = self
            .active
            .clone()
            .ok_or_else(|| Error::NotFound("active profile".to_string()))?;
        let profile = self
            .profiles
            .iter_mut()
            .find(|profile| profile.id == id)
            .ok_or_else(|| Error::NotFound(format!("profile {id}")))?;
        profile.settings = settings;
        Ok(())
    }

    /// Repairs the `active` id if it points to a missing profile (falls back to the first one).
    pub fn normalize(&mut self) {
        if self.active_profile().is_none() {
            self.active = self.profiles.first().map(|p| p.id.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_between_core_account_and_profile() {
        let account = Account::offline(7, "   ");
        let profile = Profile::from_account(&account);
        assert_eq!(profile.username, "Player_007");
        assert_eq!(profile.kind, ProfileKind::Offline);
        assert_eq!(profile.to_account(), account);

        let offline = Profile::offline(2, "Alex");
        assert_eq!(offline.kind, ProfileKind::Offline);
        assert_eq!(offline.account_kind(), AccountKind::Offline);
        let ms = Profile::new("m1", "Steve", ProfileKind::Microsoft, "uuid");
        assert_eq!(ms.to_account().kind, AccountKind::Microsoft);
    }

    #[test]
    fn manages_profiles_and_active_selection() {
        let mut data = ProfileData::default();
        assert!(data.active_profile().is_none());
        data.upsert(Profile::offline(1, "Steve")).unwrap();
        data.upsert(Profile::offline(2, "Alex")).unwrap();
        assert_eq!(data.active.as_deref(), Some("acc-offline-1"));
        assert_eq!(data.active_profile().unwrap().username, "Steve");

        data.set_active("acc-offline-2").unwrap();
        assert_eq!(data.active_profile().unwrap().username, "Alex");
        assert!(matches!(data.set_active("missing"), Err(Error::NotFound(_))));

        let removed = data.remove("acc-offline-2").unwrap();
        assert_eq!(removed.username, "Alex");
        assert_eq!(data.active.as_deref(), Some("acc-offline-1"));
        assert!(matches!(data.remove("missing"), Err(Error::NotFound(_))));

        data.active = Some("ghost".into());
        data.normalize();
        assert_eq!(data.active.as_deref(), Some("acc-offline-1"));
    }

    #[test]
    fn profiles_keep_independent_settings() {
        let mut data = ProfileData::default();
        data.upsert(Profile::offline(1, "Steve")).unwrap();
        data.upsert(Profile::offline(2, "Alex")).unwrap();
        assert_eq!(data.active_settings().language, "en");
        assert_eq!(data.active_settings(), AppSettings::default());

        let mut steve = AppSettings::default();
        steve.language = "vi".into();
        steve.java_path = Some("/jdk/temurin-21/bin/java".into());
        steve.width = 1920;
        steve.height = 1080;
        steve.jvm_args = "-Xmx8G".into();
        steve.auto_open_console = false;
        data.set_active_settings(steve.clone()).unwrap();
        assert_eq!(data.active_settings(), steve);

        data.set_active("acc-offline-2").unwrap();
        assert_eq!(data.active_settings(), AppSettings::default());

        let mut alex = AppSettings::default();
        alex.java_path = Some("/jdk/temurin-17/bin/java".into());
        alex.width = 1600;
        data.set_active_settings(alex.clone()).unwrap();

        data.set_active("acc-offline-1").unwrap();
        assert_eq!(data.find("acc-offline-1").unwrap().settings, steve);
        assert_eq!(data.find("acc-offline-2").unwrap().settings, alex);

        data.active = Some("ghost".into());
        assert!(matches!(
            data.set_active_settings(AppSettings::default()),
            Err(Error::NotFound(_))
        ));
    }

    #[test]
    fn validates_and_creates_per_profile_instances_dir() {
        let mut data = ProfileData::default();
        let invalid = Profile::new("", "Steve", ProfileKind::Offline, "uuid");
        assert!(matches!(data.upsert(invalid), Err(Error::MissingField(_))));

        let profile = Profile::new("p1", "Steve", ProfileKind::Offline, "uuid");
        let root = std::env::temp_dir().join(format!("less-profile-inst-{}", std::process::id()));
        let dir = profile.ensure_instances_dir(&root).unwrap();
        assert_eq!(dir, root.join("instances").join("p1"));
        assert!(dir.is_dir());
        let _ = fs::remove_dir_all(&root);
    }
}
