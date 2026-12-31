//! Adding and switching accounts.

use less_core::{Account, LogLevel, Nav};
use less_i18n::{self as i18n, Key};
use rune::Tx;

use crate::state::{LessState, ToastKind};

impl LessState {
    /// Validates and adds a new offline or Microsoft account, making it active.
    ///
    /// # Arguments
    ///
    /// * `tx` - Mutable Rune transaction used to arm launcher timers after adding.
    ///
    /// # Returns
    ///
    /// Nothing is returned; a blank username sets a dialog error, otherwise the account is
    /// appended, selected, persisted, the dialog closes, and a log/toast are emitted.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.draft_username.replace_text("Steve".into());
    /// state.submit_add_account(&mut tx);
    /// ```
    pub fn submit_add_account(&mut self, tx: &mut Tx) {
        let username = self.draft_username.text.trim().to_string();
        if username.is_empty() {
            self.dialog_error = Some(i18n::tr(self.lang, Key::ErrAccountNameEmpty).into());
            return;
        }
        let id = self.allocate_account_seq();
        let kind = self.draft_account_kind;
        let mut account = Account::offline(id, &username);
        account.id = format!("acc-custom-{id}");
        account.kind = kind;
        if kind == less_core::AccountKind::Microsoft {
            account.uuid = format!("{id:08x}-0000-4000-8000-{id:012x}");
        }
        let username = account.username.clone();
        self.sync_general_config();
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

    /// Logs out the current account, showing the onboarding profile picker.
    ///
    /// The profile record, its settings and its instances stay stored and are not deleted.
    ///
    /// # Arguments
    ///
    /// * `tx` - Mutable Rune transaction used to arm launcher timers after logging out.
    ///
    /// # Returns
    ///
    /// Nothing is returned; menus/dialogs close, an active launch is stopped, onboarding state
    /// is reset to the home nav, profiles are persisted, and a log/toast are emitted.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.logout_current_account(&mut tx);
    /// ```
    pub fn logout_current_account(&mut self, tx: &mut Tx) {
        let Some(account) = self.accounts.get(self.active_account).cloned() else {
            return;
        };
        self.close_dialog();
        self.close_sidebar_account_menu();
        self.close_onboarding_profile_menu();
        if self.launch.is_active() {
            self.launch.stop();
            self.finish_playtime();
        }
        self.sync_active_instances();
        self.sync_active_settings();
        self.onboarded = false;
        self.onboarding_error = None;
        self.draft_username.replace_text("");
        self.nav = Nav::Home;
        self.instance_menu_open = false;
        self.instance_actions_menu = None;
        self.persist_profiles();
        self.add_log(
            LogLevel::Info,
            format!("[Auth] Logged out {}", account.username),
        );
        self.toast(
            i18n::tf(
                self.lang,
                Key::ToastLoggedOut,
                &[("name", &account.username)],
            ),
            ToastKind::Info,
        );
        self.arm_timers(tx);
    }

    /// Switches the active account to `index` and loads its settings and instances.
    ///
    /// # Arguments
    ///
    /// * `index` - Zero-based index of the account to activate; out-of-range values are ignored.
    /// * `tx` - Mutable Rune transaction used to arm launcher timers after switching.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the active account is updated, instance/settings state is synced,
    /// profiles are persisted, and a log entry and success toast are emitted.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.switch_account(1, &mut tx);
    /// ```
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
