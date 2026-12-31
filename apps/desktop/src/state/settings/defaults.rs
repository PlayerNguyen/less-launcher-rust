//! Default settings seeded into new player profiles from the launcher config.

use less_core::AppSettings;

use crate::state::LessState;

impl LessState {
    /// Clamped default RAM (GB) used for newly created instances.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The launcher config's default RAM clamped to the supported minimum and maximum in gigabytes.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let ram_gb = state.default_ram_gb();
    /// ```
    pub(crate) fn default_ram_gb(&self) -> u8 {
        self.app_config
            .default_ram_gb
            .clamp(less_core::MIN_RAM_GB, less_core::MAX_RAM_GB)
    }

    /// Builds the initial settings for a profile that has no saved settings yet.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// An [`AppSettings`] value seeded from the launcher config with defaults for blank or invalid fields.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let settings = state.new_profile_settings();
    /// ```
    pub(crate) fn new_profile_settings(&self) -> AppSettings {
        let defaults = AppSettings::default();
        let width = if self.app_config.width > 0 {
            self.app_config.width
        } else {
            defaults.width
        };
        let height = if self.app_config.height > 0 {
            self.app_config.height
        } else {
            defaults.height
        };
        let java_path = self
            .app_config
            .java_path
            .clone()
            .filter(|path| !path.trim().is_empty())
            .or_else(|| defaults.java_path.clone());
        let jvm_args = if self.app_config.jvm_args.trim().is_empty() {
            less_core::default_jvm_args()
        } else {
            self.app_config.jvm_args.clone()
        };
        let mut settings = AppSettings {
            width,
            height,
            java_path: java_path.clone(),
            jvm_args: jvm_args.clone(),
            ..defaults
        };
        if let Some(profile) = settings.java_profiles.first_mut() {
            profile.path = java_path;
            profile.jvm_args = jvm_args;
        }
        settings
    }
}
