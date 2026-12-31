//! Global launcher config persistence and release-notes popup state.

use std::path::PathBuf;

use less_config::{ConfigStore, LauncherConfig};
use less_i18n::Lang;
use less_update::ReleaseNotes;

use crate::state::{Dialog, LessState};

impl LessState {
    /// Applies the persisted global config, language and pending release-notes popup.
    ///
    /// # Arguments
    ///
    /// * `store` - The config store used for later saves.
    /// * `config` - The persisted launcher configuration to sanitize and apply.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the state's config, language, localized content and release-notes popup are updated.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let store = ConfigStore::new(path);
    /// let config = store.load().unwrap_or_default();
    /// state.apply_app_config(store, config);
    /// ```
    pub(crate) fn apply_app_config(&mut self, store: ConfigStore, config: LauncherConfig) {
        self.config_store = Some(store);
        self.app_config = config;
        self.app_config.sanitize();
        self.sidebar_compact = self.app_config.sidebar_compact;
        self.sync_general_fields_from_config();
        if let Some(lang) = Lang::from_code(&self.app_config.language) {
            self.lang = lang;
            self.refresh_localized_content();
        }
        self.init_release_notes_state();
    }

    /// Persists the current launcher configuration through the attached config store.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing is returned; save failures are logged to stderr.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.save_app_config();
    /// ```
    pub(crate) fn save_app_config(&mut self) {
        let Some(store) = self.config_store.clone() else {
            return;
        };
        if let Err(error) = store.save(&self.app_config) {
            eprintln!("[LessLauncher] Could not save config: {error}");
        }
    }

    /// Initializes release-notes popup state from the last seen version and pending notes file.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing is returned; updates the release-notes popup and last seen version as needed.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.init_release_notes_state();
    /// ```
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

    /// Returns the path to the pending release-notes JSON file under the app data root.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// `Some(PathBuf)` with the pending notes path, or `None` when the app data root is unavailable.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// if let Some(path) = state.pending_notes_path() {
    ///     println!("pending notes at {}", path.display());
    /// }
    /// ```
    pub(crate) fn pending_notes_path(&self) -> Option<PathBuf> {
        self.app_data_root()
            .ok()
            .map(|root| root.join("updates").join("pending-notes.json"))
    }

    /// Reads and parses pending release notes from disk.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// `Some(ReleaseNotes)` when the pending notes file exists and parses, otherwise `None`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let notes = state.read_pending_notes();
    /// ```
    pub(crate) fn read_pending_notes(&self) -> Option<ReleaseNotes> {
        let path = self.pending_notes_path()?;
        let text = std::fs::read_to_string(path).ok()?;
        ReleaseNotes::parse(&text).ok()
    }

    /// Writes release notes to the pending notes file, creating parent directories as needed.
    ///
    /// # Arguments
    ///
    /// * `notes` - The release notes to serialize as pretty JSON.
    ///
    /// # Returns
    ///
    /// Nothing is returned; write errors are ignored.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.write_pending_notes(&notes);
    /// ```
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
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the popup is cleared and the last seen version is persisted.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.finish_release_notes();
    /// ```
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
