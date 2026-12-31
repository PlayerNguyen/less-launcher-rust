//! Profile persistence and restoration.

use less_core::Nav;

use crate::state::LessState;

impl LessState {
    /// Applies persisted profile data to the in-memory accounts, settings and instances.
    ///
    /// # Arguments
    ///
    /// * `data` - Persisted profile data containing active id, profiles, settings and instances.
    ///
    /// # Returns
    ///
    /// Nothing is returned; accounts, profile maps, active selection and onboarding state are
    /// replaced with the persisted values.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.apply_profile_data(&profile_data);
    /// ```
    pub fn apply_profile_data(&mut self, data: &less_profile::ProfileData) {
        self.accounts = data
            .profiles
            .iter()
            .map(less_profile::Profile::to_account)
            .collect();
        self.profile_settings = data
            .profiles
            .iter()
            .map(|profile| (profile.id.clone(), profile.settings.clone()))
            .collect();
        self.profile_instances = data
            .profiles
            .iter()
            .map(|profile| (profile.id.clone(), profile.instances.clone()))
            .collect();
        self.profile_selected_instances = data
            .profiles
            .iter()
            .map(|profile| {
                (
                    profile.id.clone(),
                    profile.selected_instance.clone().unwrap_or_default(),
                )
            })
            .collect();
        self.active_account = data
            .active
            .as_deref()
            .and_then(|id| self.accounts.iter().position(|account| account.id == id))
            .unwrap_or(0);
        self.onboarded = !self.accounts.is_empty();
        self.next_account_seq = super::ids::max_account_seq(&self.accounts) + 1;
        if self.onboarded {
            self.load_active_instances();
            self.load_active_settings();
            self.next_instance_seq = self.instances.len() as u32 + 1;
            self.onboarding_error = None;
            self.nav = Nav::Home;
        } else {
            self.instances.clear();
            self.selected_instance.clear();
        }
    }

    /// Writes the current accounts, active profile, per-profile settings and per-profile
    /// instances back to `profile.json`.
    ///
    /// No-op for in-memory states without a profile store.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the profile store is updated, or an error is printed to stderr when
    /// saving fails.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.persist_profiles();
    /// ```
    pub fn persist_profiles(&mut self) {
        let Some(store) = self.profile_store.clone() else {
            return;
        };
        self.ensure_valid_selection();
        let existing = store.load().unwrap_or_default();
        let active_id = self
            .accounts
            .get(self.active_account)
            .map(|account| account.id.clone());
        let profiles = self
            .accounts
            .iter()
            .map(|account| {
                let mut profile = less_profile::Profile::from_account(account);
                profile.settings = self
                    .profile_settings
                    .get(&account.id)
                    .cloned()
                    .unwrap_or_default();
                let is_active = active_id.as_deref() == Some(account.id.as_str());
                profile.instances = if is_active {
                    self.instances.clone()
                } else {
                    self.profile_instances
                        .get(&account.id)
                        .cloned()
                        .unwrap_or_default()
                };
                let selected = if is_active {
                    self.selected_instance.clone()
                } else {
                    self.profile_selected_instances
                        .get(&account.id)
                        .cloned()
                        .unwrap_or_default()
                };
                profile.selected_instance = (!selected.trim().is_empty()).then_some(selected);
                profile.normalize_instances();
                profile.instances_dir = existing
                    .profiles
                    .iter()
                    .find(|saved| saved.id == account.id)
                    .and_then(|saved| saved.instances_dir.clone());
                profile
            })
            .collect();
        let data = less_profile::ProfileData {
            active: active_id,
            profiles,
        };
        if let Err(err) = store.save(&data) {
            eprintln!("[LessLauncher] Could not save profile: {err}");
        }
    }

}
