//! Permanent profile deletion, confirmation and error reporting.

use less_core::{LogLevel, Nav};
use less_i18n::{self as i18n, Key};
use rune::Tx;

use super::cleanup::{CleanupScope, remove_profile_data};
use super::delete_scope::{other_owned_data, owned_instance_ids};
use crate::state::{Dialog, LessState, ToastKind};

impl LessState {
    /// Permanently removes the profile, its instances and owned on-disk data.
    ///
    /// # Arguments
    ///
    /// * `tx` - Runtime transaction used to arm timers after the state update.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the profile is removed from state and storage and the dialog closes.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.open_dialog(Dialog::DeleteProfile(profile_id));
    /// state.confirm_delete_profile(&mut tx);
    /// ```
    pub fn confirm_delete_profile(&mut self, tx: &mut Tx) {
        let Dialog::DeleteProfile(id) = self.dialog.clone() else {
            return;
        };
        let Some(index) = self.accounts.iter().position(|account| account.id == id) else {
            self.close_dialog();
            self.add_log(
                LogLevel::Warn,
                format!("[Profiles] Cannot delete missing profile {id}"),
            );
            self.toast(
                i18n::tr(self.lang, Key::ErrProfileDeleteNotFound),
                ToastKind::Warning,
            );
            self.arm_timers(tx);
            return;
        };
        if self.launch.is_active() {
            self.launch.stop();
            self.finish_playtime();
        }
        self.sync_active_instances();
        self.sync_active_settings();
        let account = self.accounts[index].clone();
        let saved_data = self.profile_store.as_ref().and_then(|store| store.load().ok());
        let saved = saved_data.as_ref().and_then(|data| data.find(&id));
        let instance_ids = owned_instance_ids(self, &id, saved);
        let (other_instances, other_profiles, other_dirs) =
            other_owned_data(self, &saved_data, index);
        let cleanup_error = remove_profile_data(
            self,
            &CleanupScope {
                profile_id: &id,
                saved,
                instance_ids: &instance_ids,
                other_instance_ids: &other_instances,
                other_profile_ids: &other_profiles,
                other_saved_dirs: &other_dirs,
            },
        );
        self.remove_profile_state(index, &id);
        self.close_onboarding_profile_menu();
        self.close_dialog();
        self.persist_profiles();
        self.add_log(
            LogLevel::Info,
            format!("[Profiles] Deleted profile {} ({})", account.username, account.id),
        );
        self.report_profile_deleted(&account.username, cleanup_error);
        self.arm_timers(tx);
    }

    /// Removes one profile's accounts, settings and instance mappings from in-memory state.
    ///
    /// # Arguments
    ///
    /// * `index` - Index of the profile in `self.accounts`.
    /// * `id` - Profile/account identifier whose per-profile maps are removed.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the account list and active profile selection are updated.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.remove_profile_state(index, &profile_id);
    /// ```
    fn remove_profile_state(&mut self, index: usize, id: &str) {
        self.accounts.remove(index);
        self.profile_settings.remove(id);
        self.profile_instances.remove(id);
        self.profile_selected_instances.remove(id);
        if self.accounts.is_empty() {
            self.active_account = 0;
            self.onboarded = false;
            self.instances.clear();
            self.selected_instance.clear();
            self.instance_menu_open = false;
            self.instance_actions_menu = None;
            self.nav = Nav::Home;
            return;
        }
        if index == self.active_account {
            self.active_account = 0;
            self.load_active_instances();
            self.load_active_settings();
        } else if index < self.active_account {
            self.active_account -= 1;
        }
    }

    /// Logs and toasts the outcome of deleting a profile and its owned data.
    ///
    /// # Arguments
    ///
    /// * `name` - Username of the deleted profile for messages.
    /// * `cleanup_error` - Optional filesystem cleanup error to report as a warning.
    ///
    /// # Returns
    ///
    /// Nothing is returned; a log entry and toast notification are added to state.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.report_profile_deleted("Steve", None);
    /// ```
    fn report_profile_deleted(&mut self, name: &str, cleanup_error: Option<String>) {
        if let Some(error) = cleanup_error {
            self.add_log(
                LogLevel::Error,
                format!("[Profiles] Could not remove data for {name}: {error}"),
            );
            self.toast(
                i18n::tf(
                    self.lang,
                    Key::ToastProfileCleanupFailed,
                    &[("name", name), ("error", &error)],
                ),
                ToastKind::Warning,
            );
        } else {
            self.add_log(LogLevel::Info, format!("[Profiles] Removed data for {name}"));
            self.toast(
                i18n::tf(self.lang, Key::ToastProfileDeleted, &[("name", name)]),
                ToastKind::Success,
            );
        }
    }
}
