//! User actions for starting update downloads and toggling auto-check.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use less_http_client::HttpClient;
use less_i18n::{self as i18n, Key};
use rune::Tx;

use crate::state::{
    LessState, ToastKind, UpdateJob, UpdateJobKind, UpdateJobOutcome, UpdateStatus,
};

impl LessState {
    /// Starts downloading the available update when the titlebar indicator is pressed.
    ///
    /// # Arguments
    ///
    /// * `tx` - Rune transaction used to arm timers after the action.
    ///
    /// # Returns
    ///
    /// Nothing. Spawns a background download worker, records the update job and progress state, or shows a warning toast when unavailable.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.start_update_download(&mut tx);
    /// ```
    pub fn start_update_download(&mut self, tx: &mut Tx) {
        let UpdateStatus::Available(info) = self.update_status.clone() else {
            return;
        };
        if !self.update_production {
            self.toast(
                i18n::tr(self.lang, Key::UpdatesUnavailableDev),
                ToastKind::Warning,
            );
            self.arm_timers(tx);
            return;
        }
        if self.update_job.is_some() {
            return;
        }
        let root = match self.app_data_root() {
            Ok(root) => root,
            Err(error) => {
                self.toast(
                    i18n::tf(self.lang, Key::UpdatesFailedToast, &[("error", &error)]),
                    ToastKind::Warning,
                );
                self.arm_timers(tx);
                return;
            }
        };
        let cache_dir = root
            .join("cache")
            .join("updates")
            .join(info.version.trim_start_matches('v'));
        let progress = Arc::new(AtomicU32::new(0.0f32.to_bits()));
        let cancel = Arc::new(AtomicBool::new(false));
        let slot = Arc::new(Mutex::new(None));
        let worker_info = info.clone();
        let worker_progress = Arc::clone(&progress);
        let worker_cancel = Arc::clone(&cancel);
        let worker_slot = Arc::clone(&slot);
        let worker_cache = cache_dir.clone();
        std::thread::spawn(move || {
            let client = HttpClient::new();
            let outcome = less_update::download_asset(
                &client,
                &worker_info.asset,
                &worker_cache,
                Some(&worker_info.checksum),
                Some(&worker_cancel),
                |written, total| {
                    let fraction = total
                        .filter(|bytes| *bytes > 0)
                        .map(|bytes| (written as f32 / bytes as f32 * 0.92).min(0.92))
                        .unwrap_or(0.0);
                    worker_progress.store(fraction.to_bits(), Ordering::Relaxed);
                },
            )
            .map(UpdateJobOutcome::Download)
            .map_err(|error| error.to_string());
            if let Ok(mut guard) = worker_slot.lock() {
                *guard = Some(outcome);
            }
        });
        self.add_log(
            less_core::LogLevel::Info,
            format!("[Updater] Downloading {}...", info.version),
        );
        self.update_status = UpdateStatus::Downloading { progress: 0.0 };
        self.update_job = Some(UpdateJob {
            kind: UpdateJobKind::Download,
            info: Some(info),
            result: slot,
            progress,
            cancel,
        });
        self.arm_timers(tx);
    }

    /// Toggles automatic update checks in the global launcher config.
    ///
    /// # Arguments
    ///
    /// * `tx` - Rune transaction used to arm timers after saving.
    ///
    /// # Returns
    ///
    /// Nothing. Flips and persists the auto-check setting, then shows a saved toast.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.toggle_auto_check_updates(&mut tx);
    /// ```
    pub fn toggle_auto_check_updates(&mut self, tx: &mut Tx) {
        self.app_config.updates.auto_check = !self.app_config.updates.auto_check;
        self.save_app_config();
        self.toast(
            i18n::tr(self.lang, Key::ToastSettingsSaved),
            ToastKind::Success,
        );
        self.arm_timers(tx);
    }
}
