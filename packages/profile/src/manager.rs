//! Profile operations: creation, conversion with `less-core` accounts, switching, per-profile
//! settings and per-profile instance collections.

use std::fs;
use std::path::{Path, PathBuf};

use less_core::{Account, AccountKind, AppSettings, Instance};
use less_error::{Error, Result};

use crate::types::{Profile, ProfileData, ProfileKind};

/// Validates that an instance has non-empty id, name and Minecraft version.
///
/// # Arguments
///
/// * `instance` - Instance to validate before storing in a profile.
///
/// # Returns
///
/// `Ok(())` when required fields are present, otherwise `Error::MissingField`.
///
/// # Examples
///
/// ```rust,ignore
/// validate_instance(&instance)?;
/// ```
fn validate_instance(instance: &Instance) -> Result<()> {
    if instance.id.trim().is_empty() {
        return Err(Error::MissingField("instance id".to_string()));
    }
    if instance.name.trim().is_empty() {
        return Err(Error::MissingField("instance name".to_string()));
    }
    if instance.version.trim().is_empty() {
        return Err(Error::MissingField("minecraft version".to_string()));
    }
    Ok(())
}

impl Profile {
    /// Creates a profile with all fields.
    ///
    /// # Arguments
    ///
    /// * `id` - Stable profile id.
    /// * `username` - Player name shown in the launcher.
    /// * `kind` - Account kind (`Microsoft` or `Offline`).
    /// * `uuid` - Player UUID used for launch arguments.
    ///
    /// # Returns
    ///
    /// A [`Profile`] without instances and with default settings.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let profile = Profile::new("p1", "Steve", ProfileKind::Offline, "uuid");
    /// ```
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
            instances: Vec::new(),
            selected_instance: None,
            settings: AppSettings::default(),
        }
    }

    /// Creates an offline profile following `Account::offline` conventions.
    ///
    /// # Arguments
    ///
    /// * `id` - Numeric offline account id.
    /// * `username` - Requested player name; empty input gets a generated fallback name.
    ///
    /// # Returns
    ///
    /// An offline [`Profile`] derived from the corresponding core account.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let profile = Profile::offline(1, "Steve");
    /// ```
    pub fn offline(id: u32, username: &str) -> Self {
        let account = Account::offline(id, username);
        Self::from_account(&account)
    }

    /// Builds a profile from a `less-core` account.
    ///
    /// # Arguments
    ///
    /// * `account` - Core account to convert into a profile.
    ///
    /// # Returns
    ///
    /// A [`Profile`] copying the account id, username, kind and uuid.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let profile = Profile::from_account(&account);
    /// ```
    pub fn from_account(account: &Account) -> Self {
        Profile {
            id: account.id.clone(),
            username: account.username.clone(),
            kind: ProfileKind::from_account_kind(account.kind),
            uuid: account.uuid.clone(),
            instances_dir: None,
            instances: Vec::new(),
            selected_instance: None,
            settings: AppSettings::default(),
        }
    }

    /// Converts the profile back into a `less-core` account.
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// An [`Account`] with the profile's id, username, kind and uuid.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let account = profile.to_account();
    /// ```
    pub fn to_account(&self) -> Account {
        Account {
            id: self.id.clone(),
            username: self.username.clone(),
            kind: self.kind.to_account_kind(),
            uuid: self.uuid.clone(),
        }
    }

    /// Converts a `ProfileKind` (re-export helper).
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// The profile kind as a core [`AccountKind`].
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let kind = profile.account_kind();
    /// ```
    pub const fn account_kind(&self) -> AccountKind {
        self.kind.to_account_kind()
    }

    /// Checks that `id` and `username` are non-empty.
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// `Ok(())` when both fields are non-empty, otherwise `Error::MissingField`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// profile.validate()?;
    /// ```
    pub fn validate(&self) -> Result<()> {
        if self.id.trim().is_empty() {
            return Err(Error::MissingField("profile id".to_string()));
        }
        if self.username.trim().is_empty() {
            return Err(Error::MissingField("profile username".to_string()));
        }
        Ok(())
    }

    /// Repairs the selected instance id: clears it when there are no instances, or falls back to
    /// the first instance when it points to a missing instance.
    ///
    /// # Arguments
    ///
    /// No arguments beyond mutable `self`.
    ///
    /// # Returns
    ///
    /// Nothing; updates `selected_instance` in place.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// profile.normalize_instances();
    /// ```
    pub fn normalize_instances(&mut self) {
        if self.instances.is_empty() {
            self.selected_instance = None;
            return;
        }
        let selected_valid = self
            .selected_instance
            .as_deref()
            .is_some_and(|id| self.instances.iter().any(|instance| instance.id == id));
        if !selected_valid {
            self.selected_instance = Some(self.instances[0].id.clone());
        }
    }

    /// Finds an instance owned by this profile.
    ///
    /// # Arguments
    ///
    /// * `id` - Instance identifier to look up.
    ///
    /// # Returns
    ///
    /// A shared reference to the matching instance, or `None`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let instance = profile.instance("vanilla-1");
    /// ```
    pub fn instance(&self, id: &str) -> Option<&Instance> {
        self.instances.iter().find(|instance| instance.id == id)
    }

    /// Finds a mutable instance owned by this profile.
    ///
    /// # Arguments
    ///
    /// * `id` - Instance identifier to look up.
    ///
    /// # Returns
    ///
    /// A mutable reference to the matching instance, or `None`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// if let Some(instance) = profile.instance_mut("vanilla-1") {
    ///     instance.ram_gb = 8;
    /// }
    /// ```
    pub fn instance_mut(&mut self, id: &str) -> Option<&mut Instance> {
        self.instances.iter_mut().find(|instance| instance.id == id)
    }

    /// Returns the instance selected for this profile, if any.
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// The selected instance reference, or `None` when no valid selection exists.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let selected = profile.selected_instance();
    /// ```
    pub fn selected_instance(&self) -> Option<&Instance> {
        let id = self.selected_instance.as_deref()?;
        self.instance(id)
    }

    /// Returns a mutable reference to the selected instance, if any.
    ///
    /// # Arguments
    ///
    /// No arguments beyond mutable `self`.
    ///
    /// # Returns
    ///
    /// A mutable reference to the selected instance, or `None`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// if let Some(instance) = profile.selected_instance_mut() {
    ///     instance.playtime_hours += 1.0;
    /// }
    /// ```
    pub fn selected_instance_mut(&mut self) -> Option<&mut Instance> {
        let id = self.selected_instance.clone()?;
        self.instance_mut(&id)
    }

    /// Adds a new instance and selects it.
    ///
    /// Returns [`Error::InvalidInput`] when an instance with the same id already exists.
    ///
    /// # Arguments
    ///
    /// * `instance` - New instance to validate and append.
    ///
    /// # Returns
    ///
    /// `Ok(())` after adding and selecting the instance, or a validation/duplicate error.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// profile.add_instance(instance)?;
    /// ```
    pub fn add_instance(&mut self, instance: Instance) -> Result<()> {
        validate_instance(&instance)?;
        if self.instances.iter().any(|existing| existing.id == instance.id) {
            return Err(Error::InvalidInput(format!(
                "instance {} already exists",
                instance.id
            )));
        }
        let id = instance.id.clone();
        self.instances.push(instance);
        self.selected_instance = Some(id);
        Ok(())
    }

    /// Adds an instance or replaces the existing one with the same id, then normalizes selection.
    ///
    /// # Arguments
    ///
    /// * `instance` - Instance to add or update.
    ///
    /// # Returns
    ///
    /// `Ok(())` when stored, or `Error::MissingField` for invalid instance fields.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// profile.upsert_instance(updated_instance)?;
    /// ```
    pub fn upsert_instance(&mut self, instance: Instance) -> Result<()> {
        validate_instance(&instance)?;
        if let Some(existing) = self
            .instances
            .iter_mut()
            .find(|existing| existing.id == instance.id)
        {
            *existing = instance;
        } else {
            self.instances.push(instance);
        }
        self.normalize_instances();
        Ok(())
    }

    /// Removes an instance by id. If it was selected, the first remaining instance is selected.
    ///
    /// Returns the removed instance or [`Error::NotFound`] when this profile has no such instance.
    ///
    /// # Arguments
    ///
    /// * `id` - Identifier of the instance to remove.
    ///
    /// # Returns
    ///
    /// The removed [`Instance`], or `Error::NotFound`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let removed = profile.remove_instance("vanilla-1")?;
    /// ```
    pub fn remove_instance(&mut self, id: &str) -> Result<Instance> {
        let index = self
            .instances
            .iter()
            .position(|instance| instance.id == id)
            .ok_or_else(|| Error::NotFound(format!("instance {id}")))?;
        let removed = self.instances.remove(index);
        self.normalize_instances();
        Ok(removed)
    }

    /// Selects an instance owned by this profile.
    ///
    /// Returns [`Error::NotFound`] when this profile has no instance with `id`.
    ///
    /// # Arguments
    ///
    /// * `id` - Identifier of an existing instance to select.
    ///
    /// # Returns
    ///
    /// `Ok(())` when selected, or `Error::NotFound`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// profile.select_instance("vanilla-1")?;
    /// ```
    pub fn select_instance(&mut self, id: &str) -> Result<()> {
        if !self.instances.iter().any(|instance| instance.id == id) {
            return Err(Error::NotFound(format!("instance {id}")));
        }
        self.selected_instance = Some(id.to_string());
        Ok(())
    }

    /// Returns this profile's own instances directory under `minecraft_root`:
    /// `<minecraft_root>/instances/<profile id>`.
    ///
    /// # Arguments
    ///
    /// * `minecraft_root` - Base data root used when no explicit `instances_dir` is set.
    ///
    /// # Returns
    ///
    /// The profile's instances directory path.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let dir = profile.profile_instances_dir(Path::new("/data/LessLauncher"));
    /// ```
    pub fn profile_instances_dir(&self, minecraft_root: &Path) -> PathBuf {
        match &self.instances_dir {
            Some(dir) => dir.clone(),
            None => minecraft_root.join("instances").join(&self.id),
        }
    }

    /// Returns the directory for one instance inside this profile's instances directory.
    ///
    /// # Arguments
    ///
    /// * `minecraft_root` - Base data root for the profile instances directory.
    /// * `instance_id` - Instance folder name.
    ///
    /// # Returns
    ///
    /// The instance directory path under this profile.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let dir = profile.instance_dir(Path::new("/data/LessLauncher"), "vanilla-1");
    /// ```
    pub fn instance_dir(&self, minecraft_root: &Path, instance_id: &str) -> PathBuf {
        self.profile_instances_dir(minecraft_root).join(instance_id)
    }

    /// Creates the profile's own instances directory if needed.
    ///
    /// # Arguments
    ///
    /// * `minecraft_root` - Base data root for the profile instances directory.
    ///
    /// # Returns
    ///
    /// The existing or newly created instances directory path, or an I/O error.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let dir = profile.ensure_instances_dir(Path::new("/data/LessLauncher"))?;
    /// ```
    pub fn ensure_instances_dir(&self, minecraft_root: &Path) -> Result<PathBuf> {
        let dir = self.profile_instances_dir(minecraft_root);
        fs::create_dir_all(&dir)?;
        Ok(dir)
    }
}

impl ProfileData {
    /// Returns the active profile, if any.
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// A reference to the profile matching `active`, or `None`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let profile = data.active_profile();
    /// ```
    pub fn active_profile(&self) -> Option<&Profile> {
        let id = self.active.as_deref()?;
        self.profiles.iter().find(|p| p.id == id)
    }

    /// Returns the active profile mutably, if any.
    ///
    /// # Arguments
    ///
    /// No arguments beyond mutable `self`.
    ///
    /// # Returns
    ///
    /// A mutable reference to the active profile, or `None`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// if let Some(profile) = data.active_profile_mut() {
    ///     profile.settings.auto_open_console = false;
    /// }
    /// ```
    pub fn active_profile_mut(&mut self) -> Option<&mut Profile> {
        let id = self.active.clone()?;
        self.profiles.iter_mut().find(|p| p.id == id)
    }

    /// Returns the instances owned by the active profile.
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// A slice of the active profile's instances, or an empty slice when no profile is active.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let instances = data.active_instances();
    /// ```
    pub fn active_instances(&self) -> &[Instance] {
        self.active_profile()
            .map(|profile| profile.instances.as_slice())
            .unwrap_or(&[])
    }

    /// Finds a profile by id.
    ///
    /// # Arguments
    ///
    /// * `id` - Profile identifier to search for.
    ///
    /// # Returns
    ///
    /// A reference to the matching profile, or `None`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let profile = data.find("acc-offline-1");
    /// ```
    pub fn find(&self, id: &str) -> Option<&Profile> {
        self.profiles.iter().find(|p| p.id == id)
    }

    /// Adds a profile or replaces the existing one with the same id.
    ///
    /// Offline profile usernames must be unique case-insensitively across other offline profiles.
    /// The first profile added becomes active automatically.
    ///
    /// # Arguments
    ///
    /// * `profile` - Profile to validate and store.
    ///
    /// # Returns
    ///
    /// `Ok(())` after upserting and normalizing active selection, or a validation/duplicate error.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// data.upsert(Profile::offline(1, "Steve"))?;
    /// ```
    pub fn upsert(&mut self, profile: Profile) -> Result<()> {
        profile.validate()?;
        let mut profile = profile;
        if profile.kind == ProfileKind::Offline
            && self.profiles.iter().any(|existing| {
                existing.id != profile.id
                    && existing.kind == ProfileKind::Offline
                    && existing
                        .username
                        .trim()
                        .eq_ignore_ascii_case(profile.username.trim())
            })
        {
            return Err(Error::InvalidInput(format!(
                "offline profile username {} already exists",
                profile.username.trim()
            )));
        }
        profile.normalize_instances();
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
    ///
    /// # Arguments
    ///
    /// * `id` - Profile identifier to remove.
    ///
    /// # Returns
    ///
    /// The removed [`Profile`], or `Error::NotFound`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let removed = data.remove("acc-offline-2")?;
    /// ```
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
    ///
    /// # Arguments
    ///
    /// * `id` - Identifier of the profile to activate.
    ///
    /// # Returns
    ///
    /// `Ok(())` when active changed, or `Error::NotFound`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// data.set_active("acc-offline-2")?;
    /// ```
    pub fn set_active(&mut self, id: &str) -> Result<()> {
        if !self.profiles.iter().any(|p| p.id == id) {
            return Err(Error::NotFound(format!("profile {id}")));
        }
        self.active = Some(id.to_string());
        Ok(())
    }

    /// Returns the active profile's settings, or defaults when no profile is active.
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// A clone of the active profile's [`AppSettings`], or the default settings.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let settings = data.active_settings();
    /// ```
    pub fn active_settings(&self) -> AppSettings {
        self.active_profile()
            .map(|profile| profile.settings.clone())
            .unwrap_or_default()
    }

    /// Replaces the active profile's settings.
    ///
    /// Returns [`Error::NotFound`] when no profile is active or the active id is missing.
    ///
    /// # Arguments
    ///
    /// * `settings` - New settings to store on the active profile.
    ///
    /// # Returns
    ///
    /// `Ok(())` when updated, or `Error::NotFound`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// data.set_active_settings(settings)?;
    /// ```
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

    /// Adds an instance to the active profile and selects it.
    ///
    /// # Arguments
    ///
    /// * `instance` - Instance to add to the active profile.
    ///
    /// # Returns
    ///
    /// `Ok(())` when added, or `Error::NotFound`/validation errors.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// data.add_instance(instance)?;
    /// ```
    pub fn add_instance(&mut self, instance: Instance) -> Result<()> {
        let profile = self
            .active_profile_mut()
            .ok_or_else(|| Error::NotFound("active profile".to_string()))?;
        profile.add_instance(instance)
    }

    /// Removes an instance from the active profile.
    ///
    /// # Arguments
    ///
    /// * `id` - Identifier of the instance to remove.
    ///
    /// # Returns
    ///
    /// The removed [`Instance`], or `Error::NotFound` when missing or no active profile exists.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let removed = data.remove_instance("alex-1")?;
    /// ```
    pub fn remove_instance(&mut self, id: &str) -> Result<Instance> {
        let profile = self
            .active_profile_mut()
            .ok_or_else(|| Error::NotFound("active profile".to_string()))?;
        profile.remove_instance(id)
    }

    /// Selects an instance owned by the active profile.
    ///
    /// # Arguments
    ///
    /// * `id` - Identifier of an instance in the active profile.
    ///
    /// # Returns
    ///
    /// `Ok(())` when selected, or `Error::NotFound`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// data.select_instance("steve-1")?;
    /// ```
    pub fn select_instance(&mut self, id: &str) -> Result<()> {
        let profile = self
            .active_profile_mut()
            .ok_or_else(|| Error::NotFound("active profile".to_string()))?;
        profile.select_instance(id)
    }

    /// Repairs the `active` id and every profile's selected instance.
    ///
    /// # Arguments
    ///
    /// No arguments beyond mutable `self`.
    ///
    /// # Returns
    ///
    /// Nothing; normalizes each profile and resets a missing/dangling active id to the first
    /// profile.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// data.normalize();
    /// ```
    pub fn normalize(&mut self) {
        for profile in &mut self.profiles {
            profile.normalize_instances();
        }
        if self.active_profile().is_none() {
            self.active = self.profiles.first().map(|p| p.id.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use less_core::Loader;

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
    fn each_profile_owns_many_instances_and_selection() {
        let mut data = ProfileData::default();
        data.upsert(Profile::offline(1, "Steve")).unwrap();
        data.upsert(Profile::offline(2, "Alex")).unwrap();

        data.add_instance(sample_instance("steve-1", "1.21.4")).unwrap();
        data.add_instance(sample_instance("steve-2", "1.20.1")).unwrap();
        let steve = data.find("acc-offline-1").unwrap();
        assert_eq!(steve.instances.len(), 2);
        assert_eq!(steve.selected_instance.as_deref(), Some("steve-2"));
        assert_eq!(steve.selected_instance().unwrap().version, "1.20.1");

        data.select_instance("steve-1").unwrap();
        assert_eq!(
            data.active_profile().unwrap().selected_instance.as_deref(),
            Some("steve-1")
        );
        assert!(matches!(
            data.select_instance("missing"),
            Err(Error::NotFound(_))
        ));
        assert!(matches!(
            data.add_instance(sample_instance("steve-1", "1.19.4")),
            Err(Error::InvalidInput(_))
        ));

        data.set_active("acc-offline-2").unwrap();
        assert!(data.active_instances().is_empty());
        data.add_instance(sample_instance("alex-1", "1.18.2")).unwrap();
        assert_eq!(data.active_instances().len(), 1);
        assert_eq!(data.find("acc-offline-1").unwrap().instances.len(), 2);

        let removed = data.remove_instance("alex-1").unwrap();
        assert_eq!(removed.id, "alex-1");
        assert!(data.active_instances().is_empty());
        assert_eq!(data.active_profile().unwrap().selected_instance, None);

        let mut steve_only = data.find("acc-offline-1").unwrap().clone();
        steve_only.remove_instance("steve-1").unwrap();
        assert_eq!(
            steve_only.selected_instance.as_deref(),
            Some("steve-2"),
            "removing the selected instance falls back to the first remaining instance"
        );
        steve_only.remove_instance("steve-2").unwrap();
        assert_eq!(steve_only.selected_instance, None);

        let orphaned = Profile {
            selected_instance: Some("ghost".into()),
            ..Profile::offline(3, "Orphan")
        };
        data.upsert(orphaned).unwrap();
        assert_eq!(
            data.find("acc-offline-3").unwrap().selected_instance,
            None
        );
    }

    #[test]
    fn invalid_instances_are_rejected() {
        let mut profile = Profile::offline(1, "Steve");
        let mut invalid = sample_instance("x", "1.21.4");
        invalid.name = "   ".into();
        assert!(matches!(
            profile.add_instance(invalid),
            Err(Error::MissingField(_))
        ));
        let mut invalid = sample_instance("x", "1.21.4");
        invalid.version.clear();
        assert!(matches!(
            profile.upsert_instance(invalid),
            Err(Error::MissingField(_))
        ));
    }

    #[test]
    fn rejects_duplicate_offline_usernames_but_allows_updates() {
        let mut data = ProfileData::default();
        data.upsert(Profile::offline(1, "Steve")).unwrap();
        assert!(matches!(
            data.upsert(Profile::offline(2, "Steve")),
            Err(Error::InvalidInput(_))
        ));
        assert!(matches!(
            data.upsert(Profile::offline(3, "  sTeVe  ")),
            Err(Error::InvalidInput(_))
        ));
        assert_eq!(data.profiles.len(), 1);

        let mut updated = data.find("acc-offline-1").unwrap().clone();
        updated.username = "STEVE".into();
        data.upsert(updated).unwrap();
        assert_eq!(data.find("acc-offline-1").unwrap().username, "STEVE");

        data.upsert(Profile::new("m1", "steve", ProfileKind::Microsoft, "uuid"))
            .unwrap();
        assert!(matches!(
            data.upsert(Profile::offline(2, "steve")),
            Err(Error::InvalidInput(_))
        ));
        assert_eq!(data.profiles.len(), 2);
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
        assert_eq!(
            profile.instance_dir(&root, "vanilla-1"),
            root.join("instances").join("p1").join("vanilla-1")
        );
        assert!(dir.is_dir());
        let _ = fs::remove_dir_all(&root);
    }
}
