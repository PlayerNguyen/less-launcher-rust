//! Profile persistence, profile switching and account management.

use less_core::{Account, Instance, LogLevel, Nav, seed_accounts, validate_username};
use less_i18n::{self as i18n, Key};
use rune::Tx;

use super::{LessState, ToastKind};

impl LessState {
    /// Applies persisted profile data to the in-memory accounts, settings and instances.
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
        self.next_account_seq = self.accounts.len() as u32 + 1;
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

    /// Ensures `selected_instance` points to an existing instance of the active profile.
    pub fn ensure_valid_selection(&mut self) {
        if self
            .instances
            .iter()
            .any(|instance| instance.id == self.selected_instance)
        {
            return;
        }
        self.selected_instance = self
            .instances
            .first()
            .map(|instance| instance.id.clone())
            .unwrap_or_default();
    }

    /// Copies the active profile's instance list and selection into its per-profile map entry.
    pub fn sync_active_instances(&mut self) {
        self.ensure_valid_selection();
        let Some(account_id) = self
            .accounts
            .get(self.active_account)
            .map(|account| account.id.clone())
        else {
            return;
        };
        self.profile_instances
            .insert(account_id.clone(), self.instances.clone());
        self.profile_selected_instances
            .insert(account_id, self.selected_instance.clone());
    }

    /// Loads the active profile's instances and selected instance into working state.
    pub fn load_active_instances(&mut self) {
        let Some(account_id) = self
            .accounts
            .get(self.active_account)
            .map(|account| account.id.clone())
        else {
            self.instances.clear();
            self.selected_instance.clear();
            return;
        };
        self.instances = self
            .profile_instances
            .get(&account_id)
            .cloned()
            .unwrap_or_default();
        self.selected_instance = self
            .profile_selected_instances
            .get(&account_id)
            .cloned()
            .unwrap_or_default();
        self.ensure_valid_selection();
    }

    /// Gives demo/test states the sample accounts and per-profile instances without onboarding.
    pub fn ensure_demo_profile(&mut self) {
        if self.onboarded {
            return;
        }
        self.accounts = seed_accounts();
        self.active_account = 0;
        self.next_account_seq = 3;
        self.onboarded = true;
        self.onboarding_error = None;
        self.profile_settings.clear();
        self.profile_instances.clear();
        self.profile_selected_instances.clear();

        let seeds = i18n::seed_instances(self.lang);
        if let Some(steve) = self.accounts.first() {
            let selected = seeds
                .first()
                .map(|instance| instance.id.clone())
                .unwrap_or_default();
            self.profile_instances
                .insert(steve.id.clone(), seeds.clone());
            self.profile_selected_instances
                .insert(steve.id.clone(), selected);
        }
        if let Some(alex) = self.accounts.get(1) {
            let alex_instances: Vec<Instance> = seeds.iter().take(2).cloned().collect();
            let selected = alex_instances
                .first()
                .map(|instance| instance.id.clone())
                .unwrap_or_default();
            self.profile_instances
                .insert(alex.id.clone(), alex_instances);
            self.profile_selected_instances
                .insert(alex.id.clone(), selected);
        }
        self.load_active_instances();
        self.next_instance_seq = self.instances.len() as u32 + 1;
    }

    pub fn submit_onboarding(&mut self, tx: &mut Tx) {
        let username = self.draft_username.text.trim().to_string();
        if let Err(error) = validate_username(&username) {
            self.onboarding_error = Some(i18n::username_error(self.lang, error).to_string());
            return;
        }
        let id = self.next_account_seq;
        self.next_account_seq += 1;
        let account = Account::offline(id, &username);
        self.accounts = vec![account];
        self.active_account = 0;
        self.onboarded = true;
        self.onboarding_error = None;
        self.nav = Nav::Home;
        self.profile_settings.clear();
        self.profile_instances.clear();
        self.profile_selected_instances.clear();
        self.instances.clear();
        self.selected_instance.clear();
        self.next_instance_seq = 1;
        self.sync_active_settings();
        self.sync_active_instances();
        self.persist_profiles();
        self.add_log(
            LogLevel::Info,
            format!("[Auth] Created profile {username} (Offline)"),
        );
        self.toast(
            i18n::tf(self.lang, Key::ToastWelcome, &[("name", &username)]),
            ToastKind::Success,
        );
        self.arm_timers(tx);
    }

    pub fn submit_add_account(&mut self, tx: &mut Tx) {
        let username = self.draft_username.text.trim().to_string();
        if username.is_empty() {
            self.dialog_error = Some(i18n::tr(self.lang, Key::ErrAccountNameEmpty).into());
            return;
        }
        let id = self.next_account_seq;
        self.next_account_seq += 1;
        let kind = self.draft_account_kind;
        let mut account = Account::offline(id, &username);
        account.id = format!("acc-custom-{id}");
        account.kind = kind;
        if kind == less_core::AccountKind::Microsoft {
            account.uuid = format!("{id:08x}-0000-4000-8000-{id:012x}");
        }
        let username = account.username.clone();
        self.sync_active_settings();
        self.sync_active_instances();
        self.accounts.push(account);
        self.active_account = self.accounts.len() - 1;
        self.load_active_instances();
        self.load_active_settings();
        self.sync_active_settings();
        self.persist_profiles();
        self.close_dialog();
        if kind == less_core::AccountKind::Microsoft {
            self.add_log(
                LogLevel::Info,
                format!("[Auth] Added Microsoft account {username} (device-code sign-in at launch)"),
            );
        } else {
            self.add_log(
                LogLevel::Info,
                format!("[Auth] Added offline account {username}"),
            );
        }
        self.toast(
            i18n::tf(self.lang, Key::ToastAccountAdded, &[("name", &username)]),
            ToastKind::Success,
        );
        self.arm_timers(tx);
    }

    pub fn switch_account(&mut self, index: usize, tx: &mut Tx) {
        if index >= self.accounts.len() {
            return;
        }
        self.sync_active_settings();
        self.sync_active_instances();
        self.active_account = index;
        self.load_active_instances();
        self.load_active_settings();
        self.persist_profiles();
        let username = self.accounts[index].username.clone();
        self.add_log(
            LogLevel::Info,
            format!("[Auth] Switched active account to {username}"),
        );
        self.toast(
            i18n::tf(self.lang, Key::ToastAccountSwitched, &[("name", &username)]),
            ToastKind::Success,
        );
        self.arm_timers(tx);
    }
}
