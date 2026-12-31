//! Dialog open/close and account kind cycling.

use less_core::{AccountKind, LogLevel};
use less_i18n::{self as i18n, Key};
use less_instance::VANILLA_PROVIDER_ID;

use crate::state::{Dialog, LessState, ToastKind};

impl LessState {
    /// Opens a dialog and prepares its associated draft state.
    ///
    /// # Arguments
    ///
    /// * `dialog` - The dialog to open, or `Dialog::None` to close any dialog.
    ///
    /// # Returns
    ///
    /// Nothing is returned; transient dialog state is reset and invalid requests close the dialog.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.open_dialog(Dialog::CreateInstance);
    /// ```
    pub fn open_dialog(&mut self, dialog: Dialog) {
        self.close_instance_actions_menu();
        self.close_sidebar_account_menu();
        self.close_onboarding_profile_menu();
        self.dialog_error = None;
        self.wizard_error_field = None;
        self.edit_error_field = None;
        self.instance_edit = None;
        self.delete_instance_remove_files = false;
        match &dialog {
            Dialog::CreateInstance => {
                let provider_id = less_instance::available_providers()
                    .first()
                    .map(|provider| provider.id())
                    .unwrap_or(VANILLA_PROVIDER_ID);
                self.reset_wizard(provider_id);
                if self.auto_fetch_manifest
                    && self.wizard_versions.is_none()
                    && self.wizard_manifest_job.is_none()
                {
                    self.start_manifest_fetch();
                }
            }
            Dialog::EditInstance(id) => {
                if !self.begin_edit_instance(id) {
                    self.dialog = Dialog::None;
                    return;
                }
            }
            Dialog::DeleteInstance(id) => {
                if !self.begin_delete_instance(id) {
                    self.dialog = Dialog::None;
                    return;
                }
            }
            Dialog::DeleteProfile(id) => {
                if !self.accounts.iter().any(|account| account.id == *id) {
                    self.add_log(
                        LogLevel::Warn,
                        format!("[Profiles] Cannot delete missing profile {id}"),
                    );
                    self.toast(
                        i18n::tr(self.lang, Key::ErrProfileDeleteNotFound),
                        ToastKind::Warning,
                    );
                    self.dialog = Dialog::None;
                    return;
                }
            }
            Dialog::AddAccount => {
                self.draft_username.replace_text("");
                self.draft_account_kind = AccountKind::Offline;
            }
            Dialog::About => {}
            Dialog::LogoutConfirm => {}
            Dialog::ReleaseNotes => {}
            Dialog::None => {}
        }
        self.dialog = dialog;
    }

    /// Closes the active dialog and clears transient dialog state.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing is returned; closing release notes also records them as seen.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.close_dialog();
    /// ```
    pub fn close_dialog(&mut self) {
        let was_release_notes = self.dialog == Dialog::ReleaseNotes;
        self.dialog = Dialog::None;
        self.dialog_error = None;
        self.wizard_error_field = None;
        self.wizard_select_open = None;
        self.instance_edit = None;
        self.edit_error_field = None;
        self.delete_instance_remove_files = false;
        self.close_instance_actions_menu();
        self.close_sidebar_account_menu();
        self.close_onboarding_profile_menu();
        if was_release_notes {
            self.finish_release_notes();
        }
    }

    /// Toggles the draft account kind between offline and Microsoft.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the draft account kind is switched.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.cycle_draft_account_kind();
    /// ```
    pub fn cycle_draft_account_kind(&mut self) {
        self.draft_account_kind = match self.draft_account_kind {
            AccountKind::Offline => AccountKind::Microsoft,
            AccountKind::Microsoft => AccountKind::Offline,
        };
    }
}
