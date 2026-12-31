//! Capture and application of settings view values.

use less_core::{AppSettings, JavaProfile};

use crate::state::LessState;

impl LessState {
    /// Captures the current settings controls as an [`AppSettings`] value.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// An [`AppSettings`] value built from the current language, theme, Java profiles, resolution fields, and toggles.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let settings = state.capture_settings();
    /// ```
    pub(super) fn capture_settings(&mut self) -> AppSettings {
        self.commit_java_draft();
        let defaults = AppSettings::default();
        let active_index = self
            .active_java_profile
            .min(self.java_profiles.len().saturating_sub(1));
        let active = self.java_profiles.get(active_index);
        AppSettings {
            language: self.lang.code().to_string(),
            theme: self.theme,
            java_path: active.and_then(|profile| profile.path.clone()),
            width: self
                .res_width
                .text
                .trim()
                .parse::<u32>()
                .ok()
                .filter(|w| *w > 0)
                .unwrap_or(defaults.width),
            height: self
                .res_height
                .text
                .trim()
                .parse::<u32>()
                .ok()
                .filter(|h| *h > 0)
                .unwrap_or(defaults.height),
            jvm_args: active
                .map(|profile| profile.jvm_args.clone())
                .unwrap_or_default(),
            auto_open_console: self.auto_console,
            verify_every_launch: self.verify_every_launch,
            java_profiles: self.java_profiles.clone(),
            active_java_profile: active.map(|profile| profile.id.clone()),
        }
    }

    /// Copies settings into the settings view controls.
    ///
    /// # Arguments
    ///
    /// * `settings` - Settings snapshot to load, including Java profiles, resolution, and toggles.
    ///
    /// # Returns
    ///
    /// Nothing. Overwrites the theme, Java profiles/draft, resolution fields, and toggles in place.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.apply_settings(&settings);
    /// ```
    pub(super) fn apply_settings(&mut self, settings: &AppSettings) {
        self.theme = settings.theme;
        self.theme_select_open = false;
        self.java_profiles = if settings.java_profiles.is_empty() {
            vec![JavaProfile {
                id: "java-21".into(),
                name: "Java 21".into(),
                major: 21,
                path: settings.java_path.clone(),
                jvm_args: settings.jvm_args.clone(),
            }]
        } else {
            settings.java_profiles.clone()
        };
        self.active_java_profile = settings
            .active_java_profile
            .as_deref()
            .and_then(|id| {
                self.java_profiles
                    .iter()
                    .position(|profile| profile.id == id)
            })
            .unwrap_or(0);
        // Legacy or manually-built settings may only set top-level java fields.
        if let Some(active) = self.java_profiles.get_mut(self.active_java_profile) {
            active.path = settings.java_path.clone();
            active.jvm_args = settings.jvm_args.clone();
        }
        self.java_dialog = None;
        self.load_java_draft(self.active_java_profile);
        self.res_width.replace_text(&settings.width.to_string());
        self.res_height.replace_text(&settings.height.to_string());
        self.auto_console = settings.auto_open_console;
        self.verify_every_launch = settings.verify_every_launch;
    }
}
