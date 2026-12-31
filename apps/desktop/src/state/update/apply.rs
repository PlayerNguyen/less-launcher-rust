//! Finishing a downloaded update and swapping the running build.

use std::path::PathBuf;

use less_i18n::{self as i18n, Key};
use less_update::{UpdateTarget, install_update, launch_installed};

use crate::state::{LessState, ToastKind, UpdateAvailableInfo, UpdateStatus};

impl LessState {
/// Finishes processing a downloaded update archive and installs or swaps the running build.
///
    /// # Arguments
    ///
    /// * `info` - Available update metadata and download details, if known.
    /// * `archive` - Path to the downloaded update archive on disk.
    ///
    /// # Returns
    ///
    /// Nothing. Writes pending notes, verifies and installs the update, exits the process on successful launch, or restores the available status after failure.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.finish_update_download(Some(info), archive_path);
    /// ```
    pub(super) fn finish_update_download(
        &mut self,
        info: Option<UpdateAvailableInfo>,
        archive: PathBuf,
    ) {
        let Some(info) = info else {
            self.update_status = UpdateStatus::Failed("missing update info".into());
            return;
        };
        self.write_pending_notes(&info.notes);
        self.update_status = UpdateStatus::Verifying;
        if !self.real_update {
            self.update_status = UpdateStatus::Restarting;
            return;
        }
        let Some(target) = self.update_target.or_else(|| UpdateTarget::current().ok()) else {
            let message = i18n::tr(self.lang, Key::UpdatesUnsupported).to_string();
            self.restore_available_after_failure(Some(info), &message);
            return;
        };
        let root = match self.app_data_root() {
            Ok(root) => root,
            Err(error) => {
                self.restore_available_after_failure(Some(info), &error);
                return;
            }
        };
        let version = info.version.trim_start_matches('v');
        let staging = root
            .join("cache")
            .join("updates")
            .join(version)
            .join("staging");
        let current_exe = match std::env::current_exe() {
            Ok(path) => path,
            Err(error) => {
                let message = error.to_string();
                self.restore_available_after_failure(Some(info), &message);
                return;
            }
        };
        self.update_status = UpdateStatus::Installing;
        match install_update(&archive, &current_exe, &staging, target) {
            Ok(launch_path) => match launch_installed(&launch_path, target) {
                Ok(()) => {
                    self.update_status = UpdateStatus::Restarting;
                    std::process::exit(0);
                }
                Err(error) => {
                    let message = error.to_string();
                    self.restore_available_after_failure(Some(info), &message);
                }
            },
            Err(error) => {
                let message = error.to_string();
                self.restore_available_after_failure(Some(info), &message);
            }
        }
    }

/// Logs an update failure, shows a warning toast, and restores the update status.
    ///
    /// # Arguments
    ///
    /// * `info` - Available update metadata to restore when present; otherwise the status becomes failed.
    /// * `error` - Human-readable error message for logging, toast display, and failure status.
    ///
    /// # Returns
    ///
    /// Nothing. Updates the error log, toast, and `update_status` in place.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.restore_available_after_failure(Some(info), "network error");
    /// ```
    pub(super) fn restore_available_after_failure(
        &mut self,
        info: Option<UpdateAvailableInfo>,
        error: &str,
    ) {
        self.add_log(
            less_core::LogLevel::Error,
            format!("[Updater] Update failed: {error}"),
        );
        self.toast(
            i18n::tf(self.lang, Key::UpdatesFailedToast, &[("error", error)]),
            ToastKind::Warning,
        );
        self.update_status = match info {
            Some(info) => UpdateStatus::Available(info),
            None => UpdateStatus::Failed(error.to_string()),
        };
    }
}
