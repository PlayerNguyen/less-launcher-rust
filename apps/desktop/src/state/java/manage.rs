//! Java profile deletion and runtime detection.

use std::path::Path;
use std::sync::atomic::Ordering;

use less_core::LogLevel;
use less_i18n::{self as i18n, Key};
use rune::Tx;

use crate::state::{LessState, ToastKind};

impl LessState {
    /// Deletes the Java profile at `index` and removes its runtime download when needed.
    ///
    /// # Arguments
    ///
    /// * `index` - Zero-based index of the Java profile to delete; out-of-range values are
    ///   ignored.
    /// * `tx` - Mutable Rune transaction used to arm launcher timers after deleting.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the profile is removed, an in-progress download targeting it is
    /// cancelled and its unused install directory removed, the active profile/draft state is
    /// adjusted, and settings are synced and persisted.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.delete_java_profile(0, &mut tx);
    /// ```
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
    ///
    /// # Arguments
    ///
    /// * `tx` - Mutable Rune transaction used to arm launcher timers after detection.
    ///
    /// # Returns
    ///
    /// Nothing is returned; on a match the draft path is updated, the profile is committed,
    /// settings are persisted and a success toast is shown. Otherwise a warning is logged and
    /// toasted.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.detect_java_for_dialog(&mut tx);
    /// ```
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
}
