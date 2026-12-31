//! Demo profile seeding and first-run onboarding.

use less_core::{Account, AccountKind, Instance, LogLevel, Nav, seed_accounts, validate_username};
use less_i18n::{self as i18n, Key};
use rune::Tx;

use crate::state::{LessState, ToastKind};

impl LessState {
    /// Gives demo/test states the sample accounts and per-profile instances without onboarding.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing is returned; seeded accounts, instances and selection state are populated in place.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let mut state = LessState::default();
    /// state.ensure_demo_profile();
    /// assert!(state.onboarded);
    /// ```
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

    /// Validates the onboarding username and creates the first offline profile.
    ///
    /// # Arguments
    ///
    /// * `tx` - Runtime transaction used to arm timers after the profile is created.
    ///
    /// # Returns
    ///
    /// Nothing is returned; on success the profile is persisted and the launcher enters the home
    /// view, while invalid or duplicate offline usernames set `onboarding_error`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.draft_username.replace_text("Steve");
    /// state.submit_onboarding(&mut tx);
    /// ```
    pub fn submit_onboarding(&mut self, tx: &mut Tx) {
        let username = self.draft_username.text.trim().to_string();
        if let Err(error) = validate_username(&username) {
            self.onboarding_error = Some(i18n::username_error(self.lang, error).to_string());
            return;
        }
        let taken = self.accounts.iter().any(|account| {
            account.kind == AccountKind::Offline
                && account.username.trim().eq_ignore_ascii_case(&username)
        });
        if taken {
            self.onboarding_error =
                Some(i18n::tr(self.lang, Key::OnboardingUsernameTaken).to_string());
            return;
        }
        self.sync_general_config();
        let id = self.allocate_account_seq();
        let account = Account::offline(id, &username);
        self.sync_active_instances();
        self.sync_active_settings();
        self.accounts.push(account);
        self.active_account = self.accounts.len() - 1;
        self.onboarded = true;
        self.onboarding_error = None;
        self.close_onboarding_profile_menu();
        self.nav = Nav::Home;
        self.instances.clear();
        self.selected_instance.clear();
        self.next_instance_seq = 1;
        self.load_active_instances();
        self.load_active_settings();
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
}
