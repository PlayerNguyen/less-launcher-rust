//! [`LauncherConfig`] defaults, conversions and filesystem layout helpers.

use std::path::{Path, PathBuf};

use less_core::{AppSettings, DEFAULT_RAM_GB, MAX_RAM_GB, MIN_RAM_GB};
use less_i18n::Lang;

use crate::types::LauncherConfig;

/// Default root directory (relative `.minecraft`).
pub const DEFAULT_ROOT_DIR: &str = ".minecraft";

/// File name of the launcher config inside the Minecraft root.
pub const CONFIG_FILE_NAME: &str = "launcher.json";

impl Default for LauncherConfig {
    /// Creates a launcher config populated from core default app settings.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A `LauncherConfig` with default language, theme, Java, window, JVM and RAM fields.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use less_config::LauncherConfig;
    /// let config = LauncherConfig::default();
    /// ```
    fn default() -> Self {
        let core = AppSettings::default();
        LauncherConfig {
            language: core.language.clone(),
            theme: core.theme,
            java_path: core.java_path,
            width: core.width,
            height: core.height,
            jvm_args: core.jvm_args,
            sidebar_compact: false,
            auto_open_console: core.auto_open_console,
            verify_every_launch: core.verify_every_launch,
            default_ram_gb: DEFAULT_RAM_GB,
            root_dir: PathBuf::from(DEFAULT_ROOT_DIR),
            updates: crate::types::UpdatePrefs::default(),
        }
    }
}

impl LauncherConfig {
    /// Builds a config from `less-core` app settings, keeping default RAM and root dir.
    ///
    /// # Arguments
    ///
    /// * `settings` - Core app settings to copy language, theme, Java, display and JVM fields from.
    ///
    /// # Returns
    ///
    /// A `LauncherConfig` with copied settings and default RAM, root dir and update preferences.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use less_config::LauncherConfig;
    /// # use less_core::AppSettings;
    /// let settings = AppSettings::default();
    /// let config = LauncherConfig::from_settings(&settings);
    /// ```
    pub fn from_settings(settings: &AppSettings) -> Self {
        LauncherConfig {
            language: settings.language.clone(),
            theme: settings.theme,
            java_path: settings.java_path.clone(),
            width: settings.width,
            height: settings.height,
            jvm_args: settings.jvm_args.clone(),
            sidebar_compact: false,
            auto_open_console: settings.auto_open_console,
            verify_every_launch: settings.verify_every_launch,
            default_ram_gb: DEFAULT_RAM_GB,
            root_dir: PathBuf::from(DEFAULT_ROOT_DIR),
            updates: crate::types::UpdatePrefs::default(),
        }
    }

    /// Converts the Java/memory/display fields back into `less-core` app settings.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Normalized `AppSettings` with copied language, theme, Java, display and JVM fields.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use less_config::LauncherConfig;
    /// let settings = LauncherConfig::default().to_settings();
    /// ```
    pub fn to_settings(&self) -> AppSettings {
        let mut settings = AppSettings {
            language: self.language.clone(),
            theme: self.theme,
            java_path: self.java_path.clone(),
            width: self.width,
            height: self.height,
            jvm_args: self.jvm_args.clone(),
            auto_open_console: self.auto_open_console,
            verify_every_launch: self.verify_every_launch,
            java_profiles: Vec::new(),
            active_java_profile: None,
        };
        settings.normalize_java_profiles();
        settings
    }

    /// Resolves the configured language code; unknown codes fall back to [`Lang::En`].
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The parsed `Lang` for `self.language`, or `Lang::En` when unrecognized.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use less_config::LauncherConfig;
    /// let lang = LauncherConfig::default().lang();
    /// ```
    pub fn lang(&self) -> Lang {
        Lang::from_code(&self.language).unwrap_or(Lang::En)
    }

    /// Sets the configured language code from a [`Lang`].
    ///
    /// # Arguments
    ///
    /// * `lang` - Language whose code string is stored in `self.language`.
    ///
    /// # Returns
    ///
    /// Nothing is returned; `self.language` is updated in place.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use less_config::LauncherConfig;
    /// # use less_i18n::Lang;
    /// let mut config = LauncherConfig::default();
    /// config.set_lang(Lang::Vi);
    /// ```
    pub fn set_lang(&mut self, lang: Lang) {
        self.language = lang.code().to_string();
    }

    /// Clamps `default_ram_gb` into the supported `MIN_RAM_GB..=MAX_RAM_GB` range.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing is returned; `default_ram_gb` is clamped in place.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use less_config::LauncherConfig;
    /// let mut config = LauncherConfig::default();
    /// config.default_ram_gb = 99;
    /// config.clamp_ram();
    /// ```
    pub fn clamp_ram(&mut self) {
        self.default_ram_gb = self.default_ram_gb.clamp(MIN_RAM_GB, MAX_RAM_GB);
    }

    /// Normalises the config in place: clamps RAM and repairs zero window dimensions.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing is returned; RAM, empty Java path, window size and update interval are repaired.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use less_config::LauncherConfig;
    /// let mut config = LauncherConfig::default();
    /// config.sanitize();
    /// ```
    pub fn sanitize(&mut self) {
        self.clamp_ram();
        if self
            .java_path
            .as_deref()
            .is_some_and(|path| path.trim().is_empty())
        {
            self.java_path = None;
        }
        if self.width == 0 {
            self.width = Self::default().width;
        }
        if self.height == 0 {
            self.height = Self::default().height;
        }
        self.updates.check_interval_hours = self.updates.check_interval_hours.clamp(1, 168);
    }

    /// Minecraft root directory (`.minecraft`).
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A borrowed path to the configured Minecraft root directory.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use less_config::LauncherConfig;
    /// let root = LauncherConfig::default().root_dir();
    /// ```
    pub fn root_dir(&self) -> &Path {
        &self.root_dir
    }

    /// `<root>/versions`.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The path `<root>/versions`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use less_config::LauncherConfig;
    /// let dir = LauncherConfig::default().versions_dir();
    /// ```
    pub fn versions_dir(&self) -> PathBuf {
        self.root_dir.join("versions")
    }

    /// `<root>/libraries`.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The path `<root>/libraries`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use less_config::LauncherConfig;
    /// let dir = LauncherConfig::default().libraries_dir();
    /// ```
    pub fn libraries_dir(&self) -> PathBuf {
        self.root_dir.join("libraries")
    }

    /// `<root>/assets`.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The path `<root>/assets`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use less_config::LauncherConfig;
    /// let dir = LauncherConfig::default().assets_dir();
    /// ```
    pub fn assets_dir(&self) -> PathBuf {
        self.root_dir.join("assets")
    }

    /// `<root>/instances`.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The path `<root>/instances`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use less_config::LauncherConfig;
    /// let dir = LauncherConfig::default().instances_dir();
    /// ```
    pub fn instances_dir(&self) -> PathBuf {
        self.root_dir.join("instances")
    }

    /// `<root>/instances/<id>`.
    ///
    /// # Arguments
    ///
    /// * `id` - Instance directory identifier appended to `<root>/instances`.
    ///
    /// # Returns
    ///
    /// The path `<root>/instances/<id>`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use less_config::LauncherConfig;
    /// let dir = LauncherConfig::default().instance_dir("atm10");
    /// ```
    pub fn instance_dir(&self, id: &str) -> PathBuf {
        self.instances_dir().join(id)
    }

    /// Path of the JSON config file (`<root>/launcher.json`).
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The path `<root>/launcher.json`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use less_config::LauncherConfig;
    /// let path = LauncherConfig::default().config_file();
    /// ```
    pub fn config_file(&self) -> PathBuf {
        self.root_dir.join(CONFIG_FILE_NAME)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_matches_core_app_settings() {
        let config = LauncherConfig::default();
        let core = AppSettings::default();
        assert_eq!(config.java_path, core.java_path);
        assert_eq!(config.width, core.width);
        assert_eq!(config.height, core.height);
        assert_eq!(config.jvm_args, core.jvm_args);
        assert_eq!(config.auto_open_console, core.auto_open_console);
        assert_eq!(config.verify_every_launch, core.verify_every_launch);
        assert_eq!(config.default_ram_gb, DEFAULT_RAM_GB);
        assert_eq!(config.language, core.language);
        assert_eq!(config.theme, core.theme);
        assert_eq!(config.lang(), Lang::En);

        let roundtrip = config.to_settings();
        assert_eq!(roundtrip, core);
    }

    #[test]
    fn language_and_paths_work() {
        let mut config = LauncherConfig::default();
        assert_eq!(config.language, "en");
        assert_eq!(config.lang(), Lang::En);
        config.set_lang(Lang::Vi);
        assert_eq!(config.language, "vi");
        assert_eq!(config.lang(), Lang::Vi);
        config.language = "unknown".into();
        assert_eq!(config.lang(), Lang::En);

        config.root_dir = PathBuf::from("/games/mc");
        assert_eq!(config.versions_dir(), Path::new("/games/mc/versions"));
        assert_eq!(config.libraries_dir(), Path::new("/games/mc/libraries"));
        assert_eq!(config.assets_dir(), Path::new("/games/mc/assets"));
        assert_eq!(
            config.instance_dir("atm10"),
            Path::new("/games/mc/instances/atm10")
        );
        assert_eq!(config.config_file(), Path::new("/games/mc/launcher.json"));
    }

    #[test]
    fn sanitize_clamps_ram_and_repairs_zero_size() {
        let mut config = LauncherConfig {
            default_ram_gb: 99,
            width: 0,
            height: 0,
            ..LauncherConfig::default()
        };
        config.sanitize();
        assert_eq!(config.default_ram_gb, MAX_RAM_GB);
        assert_eq!(config.width, 1280);
        assert_eq!(config.height, 720);
        config.default_ram_gb = 1;
        config.sanitize();
        assert_eq!(config.default_ram_gb, MIN_RAM_GB);
    }
}
