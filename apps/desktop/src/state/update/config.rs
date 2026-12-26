//! Global launcher config persistence and release-notes popup state.

use std::path::PathBuf;

use less_config::{ConfigStore, LauncherConfig};
use less_i18n::Lang;
use less_update::ReleaseNotes;

use crate::state::{Dialog, LessState};

impl LessState {
    /// Applies the persisted global config, language and pending release-notes popup.
    pub(crate) fn apply_app_config(&mut self, store: ConfigStore, config: LauncherConfig) {
        self.config_store = Some(store);
        self.app_config = config;
        self.app_config.sanitize();
        self.sync_general_fields_from_config();
        if let Some(lang) = Lang::from_code(&self.app_config.language) {
            self.lang = lang;
            self.refresh_localized_content();
        }
        self.init_release_notes_state();
    }

    pub(crate) fn save_app_config(&mut self) {
        let Some(store) = self.config_store.clone() else {
            return;
        };
        if let Err(error) = store.save(&self.app_config) {
            eprintln!("[LessLauncher] Could not save config: {error}");
        }
    }

    fn init_release_notes_state(&mut self) {
        let version = self.app_version.clone();
        let seen = self.app_config.updates.last_seen_version.trim().to_string();
        if seen.is_empty() {
            self.app_config.updates.last_seen_version = version;
            self.save_app_config();
            return;
        }
        if seen == version {
            if let Some(path) = self.pending_notes_path() {
                let _ = std::fs::remove_file(path);
            }
            return;
        }
        if let Some(notes) = self.read_pending_notes() {
            self.release_notes_popup = Some(notes);
            if self.onboarded {
                self.dialog = Dialog::ReleaseNotes;
            }
        } else {
            self.app_config.updates.last_seen_version = version;
            self.save_app_config();
        }
    }

    pub(crate) fn pending_notes_path(&self) -> Option<PathBuf> {
        self.app_data_root()
            .ok()
            .map(|root| root.join("updates").join("pending-notes.json"))
    }

    pub(crate) fn read_pending_notes(&self) -> Option<ReleaseNotes> {
        let path = self.pending_notes_path()?;
        let text = std::fs::read_to_string(path).ok()?;
        ReleaseNotes::parse(&text).ok()
    }

    pub(crate) fn write_pending_notes(&self, notes: &ReleaseNotes) {
        let Some(path) = self.pending_notes_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(text) = serde_json::to_string_pretty(notes) {
            let _ = std::fs::write(path, text);
        }
    }

    /// Records that the current version's release notes were shown and clears the pending file.
    pub(crate) fn finish_release_notes(&mut self) {
        self.release_notes_popup = None;
        if let Some(path) = self.pending_notes_path() {
            let _ = std::fs::remove_file(path);
        }
        let version = self.app_version.clone();
        if self.app_config.updates.last_seen_version != version {
            self.app_config.updates.last_seen_version = version;
            self.save_app_config();
        }
    }
}
