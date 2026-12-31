//! Background JRE downloads and completion polling.

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use less_core::LogLevel;
use less_i18n::{self as i18n, Key};
use rune::Tx;

use crate::state::{JavaDownloadJob, LessState, ToastKind};

impl LessState {
    /// Starts downloading and installing a JRE for `major` in a background thread.
    ///
    /// # Arguments
    ///
    /// * `major` - Java major version to download and install, such as `21`.
    /// * `tx` - Mutable Rune transaction used to arm launcher timers after starting the job.
    ///
    /// # Returns
    ///
    /// Nothing is returned; when no download is already active, a background worker is spawned
    /// and its job handle is stored. Failures to resolve AppData are logged and toasted.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.download_jre(21, &mut tx);
    /// ```
    pub fn download_jre(&mut self, major: u32, tx: &mut Tx) {
        if self.java_download.is_some() {
            return;
        }
        let target = self.java_dialog.unwrap_or(self.active_java_profile);
        let major_label = major.to_string();
        let root = match self.app_data_root() {
            Ok(root) => root,
            Err(error) => {
                self.add_log(
                    LogLevel::Error,
                    format!("[JRE] Download failed: {error}"),
                );
                self.toast(
                    i18n::tf(
                        self.lang,
                        Key::SettingsJreDownloadFailed,
                        &[("major", &major_label), ("error", &error)],
                    ),
                    ToastKind::Warning,
                );
                self.arm_timers(tx);
                return;
            }
        };
        let install_root = root.join("runtime").join("jre");
        let scratch_root = root.join("cache").join("tmp");
        let platform = less_jre::JrePlatform::current();
        self.add_log(
            LogLevel::Info,
            i18n::tf(
                self.lang,
                Key::SettingsJreDownloading,
                &[("major", &major_label)],
            ),
        );
        let slot: Arc<Mutex<Option<std::result::Result<PathBuf, String>>>> =
            Arc::new(Mutex::new(None));
        let worker_slot = slot.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let worker_cancel = cancel.clone();
        let install_dir = install_root.join("adoptium").join(format!("java-{major}"));
        let worker_root = root.clone();
        std::thread::spawn(move || {
            let result = (|| -> less_error::Result<PathBuf> {
                less_core::ensure_app_data_layout(&worker_root)?;
                let provider = less_jre::Adoptium::new();
                let installation = less_jre::download_jre_cancellable_with_scratch(
                    &provider,
                    major,
                    &install_root,
                    &scratch_root,
                    platform,
                    &worker_cancel,
                )?;
                Ok(installation.executable)
            })()
            .map_err(|err| err.to_string());
            if let Ok(mut guard) = worker_slot.lock() {
                *guard = Some(result);
            }
        });
        self.java_download = Some(JavaDownloadJob {
            target,
            major,
            result: slot,
            cancel,
            install_dir,
        });
        self.arm_timers(tx);
    }

    /// Applies the outcome of a finished JRE download to the target Java profile.
    ///
    /// # Arguments
    ///
    /// * `target` - Zero-based index of the Java profile that requested the download.
    /// * `major` - Java major version that was downloaded.
    /// * `result` - Worker outcome containing the Java executable path on success or an error
    ///   message on failure.
    ///
    /// # Returns
    ///
    /// Nothing is returned; on success the profile path and major version are updated and
    /// persisted, while failures are logged and shown as a warning toast.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.finish_java_download(0, 21, Ok(PathBuf::from("/opt/java/bin/java")));
    /// ```
    fn finish_java_download(
        &mut self,
        target: usize,
        major: u32,
        result: std::result::Result<PathBuf, String>,
    ) {
        let major_label = major.to_string();
        match result {
            Ok(executable) => {
                let path = executable.to_string_lossy().into_owned();
                if let Some(profile) = self.java_profiles.get_mut(target) {
                    profile.path = Some(path.clone());
                }
                let renamed = self.assign_java_major(target, major);
                if self.java_dialog == Some(target) {
                    if let Some(name) = renamed {
                        self.java_name.replace_text(name);
                    }
                    self.java_path.replace_text(path.clone());
                    self.commit_java_draft_to(target);
                }
                self.sync_active_settings();
                self.persist_profiles();
                self.add_log(
                    LogLevel::Info,
                    format!("[JRE] Installed Java {major} at {path}"),
                );
                self.toast(
                    i18n::tf(
                        self.lang,
                        Key::SettingsJreDownloaded,
                        &[("major", &major_label)],
                    ),
                    ToastKind::Success,
                );
            }
            Err(error) => {
                self.add_log(LogLevel::Error, format!("[JRE] Download failed: {error}"));
                self.toast(
                    i18n::tf(
                        self.lang,
                        Key::SettingsJreDownloadFailed,
                        &[("major", &major_label), ("error", &error)],
                    ),
                    ToastKind::Warning,
                );
            }
        }
    }

    /// Checks the background JRE download and applies its result when finished.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// `true` when a completed download result was consumed and applied, or `false` when no
    /// download is running or its worker has not finished yet.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// if state.poll_java_download() {
    ///     // download finished and profile was updated
    /// }
    /// ```
    pub(crate) fn poll_java_download(&mut self) -> bool {
        let Some(job) = &self.java_download else {
            return false;
        };
        let Some(result) = crate::state::take_worker_result(&job.result) else {
            return false;
        };
        let job = self.java_download.take().expect("job checked above");
        self.finish_java_download(job.target, job.major, result);
        true
    }
}
