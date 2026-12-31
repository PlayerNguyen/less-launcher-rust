//! Java profile dialog actions and active profile selection.

use less_core::{JavaProfile, LogLevel};
use less_i18n::{self as i18n, Key};
use rune::Tx;

use crate::state::{LessState, ToastKind};

impl LessState {
    /// Opens the Java profile popup for `index`.
    ///
    /// # Arguments
    ///
    /// * `index` - Zero-based index of the Java profile to open; out-of-range values are ignored.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the previously open draft is committed, and the dialog state and
    /// shared draft controls are updated for the selected profile.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.open_java_profile_dialog(0);
    /// ```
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
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the dialog is closed and the draft controls are reloaded from the
    /// active Java profile.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.close_java_profile_dialog();
    /// ```
    pub fn close_java_profile_dialog(&mut self) {
        self.java_dialog = None;
        self.load_java_draft(self.active_java_profile);
    }

    /// Saves JVM arguments/path from the Java profile popup and persists settings.
    ///
    /// # Arguments
    ///
    /// * `tx` - Mutable Rune transaction used to arm launcher timers after saving.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the draft is committed, the dialog closes, settings are synced and
    /// persisted, and a log entry and success toast are emitted.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.save_java_profile_dialog(&mut tx);
    /// ```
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
    ///
    /// # Arguments
    ///
    /// * `index` - Zero-based index of an existing Java profile; out-of-range values are ignored.
    /// * `tx` - Mutable Rune transaction used to arm launcher timers after switching.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the active profile index is updated, settings are synced and
    /// persisted, and a log entry and success toast are emitted.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.use_java_profile(1, &mut tx);
    /// ```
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
    ///
    /// # Arguments
    ///
    /// * `tx` - Mutable Rune transaction used to arm launcher timers after adding the profile.
    ///
    /// # Returns
    ///
    /// Nothing is returned; a new Java 21 profile with a unique id is appended, opened in the
    /// dialog, synced and persisted, and a log entry is emitted.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.add_java_profile(&mut tx);
    /// ```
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
}
