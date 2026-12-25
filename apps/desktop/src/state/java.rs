//! Java runtime profiles, detection and JRE downloads.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use less_core::{JavaProfile, LogLevel};
use less_i18n::{self as i18n, Key};
use rune::Tx;

use super::{JavaDownloadJob, LessState, ToastKind};

impl LessState {
    /// Commits the shared Java draft controls into `java_profiles[index]`.
    pub(super) fn commit_java_draft_to(&mut self, index: usize) {
        let name = self.java_name.text.trim().to_string();
        let path = self.java_path.text.trim().to_string();
        let jvm_args = self.jvm_args.text.clone();
        if let Some(profile) = self.java_profiles.get_mut(index) {
            if !name.is_empty() {
                profile.name = name;
            }
            profile.path = (!path.is_empty()).then_some(path);
            profile.jvm_args = jvm_args;
        }
    }

    /// Commits the draft into the open dialog profile, or the active one when closed.
    pub(super) fn commit_java_draft(&mut self) {
        let index = self.java_dialog.unwrap_or(self.active_java_profile);
        self.commit_java_draft_to(index);
    }

    /// Updates a Java profile's major version and auto-renames default profile names.
    ///
    /// Returns the new name when it was renamed.
    fn assign_java_major(&mut self, target: usize, major: u32) -> Option<String> {
        let profile = self.java_profiles.get_mut(target)?;
        profile.major = major;
        if profile.name.trim().is_empty() || profile.name.starts_with("Java profile") {
            profile.name = format!("Java {major}");
            Some(profile.name.clone())
        } else {
            None
        }
    }

    /// Loads a Java profile into the shared draft controls.
    pub(super) fn load_java_draft(&mut self, index: usize) {
        let Some(profile) = self.java_profiles.get(index) else {
            return;
        };
        let name = profile.name.clone();
        let path = profile.path.clone().unwrap_or_default();
        let jvm_args = profile.jvm_args.clone();
        self.java_name.replace_text(name);
        self.java_path.replace_text(path);
        self.jvm_args.replace_text(jvm_args);
    }

    /// Returns `true` when the Java profile points to an existing executable file.
    pub fn java_profile_installed(profile: &JavaProfile) -> bool {
        profile
            .path
            .as_deref()
            .map(str::trim)
            .filter(|path| !path.is_empty())
            .is_some_and(|path| Path::new(path).is_file())
    }

    /// Resolves the shared AppData root, honouring test/dev override.
    pub fn app_data_root(&self) -> std::result::Result<PathBuf, String> {
        match &self.launch_data_root {
            Some(root) => Ok(root.clone()),
            None => less_core::app_data_dir().map_err(|err| {
                format!("Cannot resolve LessLauncher AppData directory: {err}")
            }),
        }
    }

    /// Resolved per-instance game folder (`<AppData>/instances/<instance_id>`).
    pub fn instance_game_dir(
        &self,
        instance: &less_core::Instance,
    ) -> std::result::Result<PathBuf, String> {
        let root = self.app_data_root()?;
        less_launch::safe_join(&root.join("instances"), &instance.id)
            .map_err(|err| format!("invalid instance folder: {err}"))
    }

    /// Directory where downloaded JREs are installed (`<root>/runtime/jre`).
    ///
    /// Never silently falls back to the system temp directory. If the root cannot be resolved
    /// this returns an empty path so callers/UI do not perform unexpected writes.
    pub fn jre_install_root(&self) -> PathBuf {
        self.app_data_root()
            .map(|root| root.join("runtime").join("jre"))
            .unwrap_or_default()
    }

    /// Selects the target Java major version for the Java profile popup.
    ///
    /// Uses an already-downloaded runtime from app data automatically when one matches.
    pub fn set_java_profile_major(&mut self, index: usize, major: u32, tx: &mut Tx) {
        if index >= self.java_profiles.len() {
            return;
        }
        self.commit_java_draft_to(index);
        let downloaded = less_jre::scan_java_roots(std::slice::from_ref(&self.jre_install_root()));
        if let Some(profile) = self.java_profiles.get_mut(index)
            && !LessState::java_profile_installed(profile)
            && let Some(installation) = downloaded
                .into_iter()
                .find(|item| item.major == Some(major))
        {
            profile.path = Some(installation.executable.to_string_lossy().into_owned());
        }
        self.assign_java_major(index, major);
        if self.java_dialog == Some(index)
            && let Some(profile) = self.java_profiles.get(index)
        {
            let name = profile.name.clone();
            let path = profile.path.clone().unwrap_or_default();
            self.java_name.replace_text(name);
            self.java_path.replace_text(path);
        } else {
            self.load_java_draft(self.active_java_profile);
        }
        self.sync_active_settings();
        self.persist_profiles();
        self.arm_timers(tx);
    }

    /// Applies a Java executable chosen from the native file picker.
    pub fn set_java_path_from_picker(&mut self, path: PathBuf, tx: &mut Tx) {
        let detected_major = path
            .parent()
            .and_then(|bin| bin.parent())
            .and_then(less_jre::inspect_java_home)
            .and_then(|installation| installation.major);
        let path = path.to_string_lossy().into_owned();
        self.java_path.replace_text(path.clone());
        self.commit_java_draft();
        let target = self.java_dialog.unwrap_or(self.active_java_profile);
        if let Some(major) = detected_major {
            if let Some(name) = self.assign_java_major(target, major)
                && self.java_dialog == Some(target)
            {
                self.java_name.replace_text(name);
            }
        }
        self.sync_active_settings();
        self.persist_profiles();
        self.add_log(
            LogLevel::Info,
            format!("[Settings] Selected Java executable {path}"),
        );
        self.arm_timers(tx);
    }

    /// Opens the Java profile popup for `index`.
    pub fn open_java_profile_dialog(&mut self, index: usize) {
        if index >= self.java_profiles.len() {
            return;
        }
        if let Some(current) = self.java_dialog {
            self.commit_java_draft_to(current);
        }
        self.java_dialog = Some(index);
        self.load_java_draft(index);
    }

    /// Closes the Java profile popup without saving the draft changes.
    pub fn close_java_profile_dialog(&mut self) {
        self.java_dialog = None;
        self.load_java_draft(self.active_java_profile);
    }

    /// Saves JVM arguments/path from the Java profile popup and persists settings.
    pub fn save_java_profile_dialog(&mut self, tx: &mut Tx) {
        let Some(index) = self.java_dialog else {
            return;
        };
        self.commit_java_draft_to(index);
        self.java_dialog = None;
        self.load_java_draft(self.active_java_profile);
        self.sync_active_settings();
        self.persist_profiles();
        let name = self
            .java_profiles
            .get(index)
            .map(|profile| profile.name.clone())
            .unwrap_or_default();
        self.add_log(
            LogLevel::Info,
            format!("[Settings] Saved Java profile {name}"),
        );
        self.toast(
            i18n::tr(self.lang, Key::ToastSettingsSaved),
            ToastKind::Success,
        );
        self.arm_timers(tx);
    }

    /// Makes `index` the active Java profile for launches.
    pub fn use_java_profile(&mut self, index: usize, tx: &mut Tx) {
        if index >= self.java_profiles.len() {
            return;
        }
        if self.java_dialog == Some(index) {
            self.commit_java_draft_to(index);
        }
        self.active_java_profile = index;
        self.load_java_draft(index);
        self.sync_active_settings();
        self.persist_profiles();
        let name = self.java_profiles[index].name.clone();
        self.add_log(
            LogLevel::Info,
            format!("[Settings] Active Java profile: {name}"),
        );
        self.toast(
            i18n::tr(self.lang, Key::ToastSettingsSaved),
            ToastKind::Success,
        );
        self.arm_timers(tx);
    }

    /// Adds a new Java profile and opens its popup.
    pub fn add_java_profile(&mut self, tx: &mut Tx) {
        if let Some(current) = self.java_dialog {
            self.commit_java_draft_to(current);
        }
        let mut seq = self.java_profiles.len() + 1;
        // Existing profiles may be downloading; indices stay stable as new profiles append.
        let id = loop {
            let candidate = format!("java-{seq}");
            if !self
                .java_profiles
                .iter()
                .any(|profile| profile.id == candidate)
            {
                break candidate;
            }
            seq += 1;
        };
        let profile = JavaProfile::new(id, format!("Java profile {seq}"), 21, None);
        let name = profile.name.clone();
        self.java_profiles.push(profile);
        let index = self.java_profiles.len() - 1;
        self.java_dialog = Some(index);
        self.load_java_draft(index);
        self.sync_active_settings();
        self.persist_profiles();
        self.add_log(
            LogLevel::Info,
            format!("[Settings] Added Java profile {name}"),
        );
        self.arm_timers(tx);
    }

    /// Deletes the Java profile at `index` and closes its popup.
    ///
    /// If that profile is currently downloading, the download is cancelled immediately and the
    /// downloaded/partial runtime directory is removed.
    pub fn delete_java_profile(&mut self, index: usize, tx: &mut Tx) {
        if index >= self.java_profiles.len() {
            return;
        }
        let mut cancelled_dir = None;
        if let Some(job) = self.java_download.as_ref()
            && job.target == index
        {
            job.cancel.store(true, Ordering::SeqCst);
            cancelled_dir = Some(job.install_dir.clone());
        }
        if cancelled_dir.is_some() {
            self.java_download = None;
        } else if let Some(job) = self.java_download.as_mut()
            && job.target > index
        {
            job.target -= 1;
        }
        let name = self.java_profiles.remove(index).name;
        if let Some(dir) = cancelled_dir {
            let still_used = self.java_profiles.iter().any(|profile| {
                profile
                    .path
                    .as_deref()
                    .is_some_and(|path| Path::new(path).starts_with(&dir))
            });
            if !still_used {
                let _ = std::fs::remove_dir_all(&dir);
                if let Some(parent) = dir.parent() {
                    let _ = std::fs::remove_dir(parent);
                }
            }
        }
        if self.java_profiles.is_empty() {
            self.active_java_profile = 0;
            self.java_dialog = None;
            self.java_path.replace_text("");
            self.jvm_args.replace_text("");
        } else {
            if self.active_java_profile == index {
                self.active_java_profile = index.min(self.java_profiles.len() - 1);
            } else if self.active_java_profile > index {
                self.active_java_profile -= 1;
            }
            self.java_dialog = None;
            self.load_java_draft(self.active_java_profile);
        }
        self.sync_active_settings();
        self.persist_profiles();
        self.add_log(
            LogLevel::Info,
            format!("[Settings] Deleted Java profile {name}"),
        );
        self.toast(
            i18n::tr(self.lang, Key::ToastSettingsSaved),
            ToastKind::Success,
        );
        self.arm_timers(tx);
    }

    /// Detects an installed Java runtime matching the profile's major version.
    pub fn detect_java_for_dialog(&mut self, tx: &mut Tx) {
        let target = self.java_dialog.unwrap_or(self.active_java_profile);
        let major = self
            .java_profiles
            .get(target)
            .map(|profile| profile.major)
            .unwrap_or(21);
        let major_label = major.to_string();
        let extra_roots = [self.jre_install_root()];
        if let Some(path) = less_jre::find_java_for_major_in(major, &extra_roots) {
            let path = path.to_string_lossy().into_owned();
            self.java_path.replace_text(path.clone());
            self.commit_java_draft();
            self.sync_active_settings();
            self.persist_profiles();
            self.add_log(
                LogLevel::Info,
                format!("[System] Auto-detected Java {major} at {path}"),
            );
            self.toast(
                i18n::tr(self.lang, Key::SettingsAutoDetectToast),
                ToastKind::Success,
            );
        } else {
            self.add_log(
                LogLevel::Warn,
                format!("[System] No Java {major} installation found"),
            );
            self.toast(
                i18n::tf(
                    self.lang,
                    Key::SettingsJavaDetectNotFound,
                    &[("major", &major_label)],
                ),
                ToastKind::Warning,
            );
        }
        self.arm_timers(tx);
    }

    /// Starts downloading and installing a JRE for `major` in a background thread.
    ///
    /// The UI stays responsive; [`super::poll`] applies the result when the worker completes.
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
    pub(super) fn poll_java_download(&mut self) -> bool {
        let Some(job) = &self.java_download else {
            return false;
        };
        let Some(result) = super::take_worker_result(&job.result) else {
            return false;
        };
        let job = self.java_download.take().expect("job checked above");
        self.finish_java_download(job.target, job.major, result);
        true
    }
}
