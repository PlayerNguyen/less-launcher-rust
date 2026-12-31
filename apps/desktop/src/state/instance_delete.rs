//! Delete-instance dialog actions and safe folder cleanup.

use less_core::LogLevel;
use less_i18n::{self as i18n, Key};
use rune::Tx;

use super::{Dialog, LessState, ToastKind};

impl LessState {
    /// Prepares the delete confirmation dialog for instance `id`.
    ///
    /// # Arguments
    ///
    /// * `id` - Instance id to validate before showing the delete confirmation.
    ///
    /// # Returns
    ///
    /// `true` when the instance exists and the dialog can be shown, or `false` after logging a warning when it is missing.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// if state.begin_delete_instance("instance-1") {
    ///     state.dialog = Dialog::DeleteInstance("instance-1".into());
    /// }
    /// ```
    pub fn begin_delete_instance(&mut self, id: &str) -> bool {
        if !self.instances.iter().any(|item| item.id == id) {
            self.add_log(
                LogLevel::Warn,
                format!("[Instances] Cannot delete missing instance {id}"),
            );
            return false;
        }
        self.delete_instance_remove_files = false;
        true
    }

    /// Toggles whether deleting an instance should also remove its game folder.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing is returned; `delete_instance_remove_files` is inverted.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.toggle_delete_instance_remove_files();
    /// ```
    pub fn toggle_delete_instance_remove_files(&mut self) {
        self.delete_instance_remove_files = !self.delete_instance_remove_files;
    }

    /// Removes the confirmed instance from the active profile, optionally deleting its folder.
    ///
    /// # Arguments
    ///
    /// * `tx` - Rune transaction used to schedule timer wake-ups after deletion.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the instance is removed from state, selection and persistence are synchronized, and success or folder-cleanup failures are reported via logs and toasts.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.dialog = Dialog::DeleteInstance("instance-1".into());
    /// state.confirm_delete_instance(&mut tx);
    /// ```
    pub fn confirm_delete_instance(&mut self, tx: &mut Tx) {
        let Dialog::DeleteInstance(id) = self.dialog.clone() else {
            return;
        };
        let Some(index) = self.instances.iter().position(|item| item.id == id) else {
            self.dialog_error = Some(i18n::tr(self.lang, Key::ErrInstanceDeleteNotFound).into());
            return;
        };
        let instance = self.instances[index].clone();
        let remove_files = self.delete_instance_remove_files;
        let folder_error = if remove_files {
            self.remove_instance_folder(&instance)
        } else {
            None
        };

        self.instances.remove(index);
        if self.selected_instance == instance.id {
            self.selected_instance.clear();
            self.ensure_valid_selection();
        }
        self.sync_active_instances();
        self.close_dialog();
        self.persist_profiles();
        self.add_log(
            LogLevel::Info,
            format!(
                "[Instances] Deleted instance {} ({})",
                instance.name, instance.id
            ),
        );
        if let Some(error) = folder_error {
            self.add_log(
                LogLevel::Error,
                format!(
                    "[Instances] Could not remove instance folder for {}: {error}",
                    instance.name
                ),
            );
            self.toast(
                i18n::tf(
                    self.lang,
                    Key::ToastInstanceFolderCleanupFailed,
                    &[("name", &instance.name), ("error", &error)],
                ),
                ToastKind::Warning,
            );
        } else {
            if remove_files {
                self.add_log(
                    LogLevel::Info,
                    format!("[Instances] Removed game folder for {}", instance.name),
                );
            }
            self.toast(
                i18n::tf(
                    self.lang,
                    Key::ToastInstanceDeleted,
                    &[("name", &instance.name)],
                ),
                ToastKind::Success,
            );
        }
        self.arm_timers(tx);
    }

    /// Deletes only this instance's folder, never shared versions/libraries/runtimes.
    ///
    /// # Arguments
    ///
    /// * `instance` - Instance whose dedicated game folder should be deleted.
    ///
    /// # Returns
    ///
    /// `Some(error)` when the folder cannot be resolved or removed, or `None` when the folder was removed or does not exist.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let error = state.remove_instance_folder(&instance);
    /// ```
    fn remove_instance_folder(&self, instance: &less_core::Instance) -> Option<String> {
        let folder = match self.instance_game_dir(instance) {
            Ok(folder) => folder,
            Err(error) => return Some(error),
        };
        if !folder.exists() {
            return None;
        }
        std::fs::remove_dir_all(&folder)
            .err()
            .map(|error| error.to_string())
    }
}
