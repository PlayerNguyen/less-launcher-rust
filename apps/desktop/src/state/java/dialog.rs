//! Java profile dialog actions and active profile selection.

use less_core::{JavaProfile, LogLevel};
use less_i18n::{self as i18n, Key};
use rune::Tx;

use crate::state::{LessState, ToastKind};

impl LessState {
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
}
