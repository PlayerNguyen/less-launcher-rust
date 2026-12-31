use serde::{Deserialize, Serialize};

use crate::ThemeId;

/// Default JVM arguments used when a Java profile is created.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// A string containing the recommended G1GC JVM flags.
///
/// # Examples
///
/// ```rust
/// assert!(less_core::default_jvm_args().contains("-XX:+UseG1GC"));
/// ```
pub fn default_jvm_args() -> String {
    "-XX:+UseG1GC -XX:+ParallelRefProcEnabled -XX:MaxGCPauseMillis=200 -XX:+UnlockExperimentalVMOptions".into()
}

/// One named Java runtime profile owned by a player profile.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct JavaProfile {
    /// Stable id inside the player's settings.
    pub id: String,
    /// Display name shown in the Java profile list.
    pub name: String,
    /// Major Java version this profile targets (for downloads).
    pub major: u32,
    /// Path to the Java executable, or `None` when no runtime is installed/configured.
    pub path: Option<String>,
    /// JVM arguments used when launching with this Java profile.
    pub jvm_args: String,
}

impl Default for JavaProfile {
    /// Creates the default Java 21 profile with auto-detected Java.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A [`JavaProfile`] for Java 21 using the detected Java path and default JVM arguments.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let profile = JavaProfile::default();
    /// assert_eq!(profile.major, 21);
    /// ```
    fn default() -> Self {
        JavaProfile {
            id: "java-21".into(),
            name: "Java 21".into(),
            major: 21,
            path: less_jre::find_java_path(),
            jvm_args: default_jvm_args(),
        }
    }
}

impl JavaProfile {
    /// Creates a new Java profile.
    ///
    /// # Arguments
    ///
    /// * `id` - Stable profile identifier.
    /// * `name` - Display name shown in the profile list.
    /// * `major` - Major Java version targeted by this profile.
    /// * `path` - Optional path to the Java executable.
    ///
    /// # Returns
    ///
    /// A [`JavaProfile`] using [`default_jvm_args`] for its JVM arguments.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let profile = JavaProfile::new("java-17", "Java 17", 17, Some("/jdk17/bin/java".into()));
    /// ```
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        major: u32,
        path: Option<String>,
    ) -> Self {
        JavaProfile {
            id: id.into(),
            name: name.into(),
            major,
            path,
            jvm_args: default_jvm_args(),
        }
    }

    /// Returns `true` when this profile has a Java executable path configured.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// `true` when [`JavaProfile::path`] is set and not blank.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let ready = profile.has_path();
    /// ```
    pub fn has_path(&self) -> bool {
        self.path
            .as_deref()
            .is_some_and(|path| !path.trim().is_empty())
    }
}

/// Launch settings for a player profile.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "AppSettingsRepr")]
pub struct AppSettings {
    /// Interface language code for this profile (`en` or `vi`). Defaults to English.
    pub language: String,
    /// Visual theme for this profile. Defaults to [`ThemeId::Oled`].
    pub theme: ThemeId,
    /// Absolute path to the active Java executable, or `None` when none is available.
    /// Serialized as `null` when missing; kept in sync with the active [`JavaProfile`].
    pub java_path: Option<String>,
    /// Game window width in pixels.
    pub width: u32,
    /// Game window height in pixels.
    pub height: u32,
    /// JVM arguments of the active Java profile.
    pub jvm_args: String,
    /// Whether to open the Logs view automatically on launch.
    pub auto_open_console: bool,
    /// Re-hash all cached game files on every launch. Off by default for faster startup.
    pub verify_every_launch: bool,
    /// All Java runtime profiles configured for this player profile.
    pub java_profiles: Vec<JavaProfile>,
    /// Id of the currently active Java profile inside `java_profiles`.
    pub active_java_profile: Option<String>,
}

impl Default for AppSettings {
    /// Creates default launch settings with English UI and one Java 21 profile.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// An [`AppSettings`] using the OLED theme, auto-detected Java and default window size.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let settings = AppSettings::default();
    /// assert_eq!(settings.language, "en");
    /// ```
    fn default() -> Self {
        let java_path = less_jre::find_java_path();
        let jvm_args = default_jvm_args();
        let java_profiles = vec![JavaProfile {
            id: "java-21".into(),
            name: "Java 21".into(),
            major: 21,
            path: java_path.clone(),
            jvm_args: jvm_args.clone(),
        }];
        AppSettings {
            language: "en".into(),
            theme: ThemeId::Oled,
            java_path,
            width: 1280,
            height: 720,
            jvm_args,
            auto_open_console: true,
            verify_every_launch: false,
            java_profiles,
            active_java_profile: Some("java-21".into()),
        }
    }
}

impl AppSettings {
    /// Repairs Java profile data and keeps the top-level Java fields in sync with the active one.
    ///
    /// Missing/empty `java_profiles` are migrated from the legacy top-level `java_path` and
    /// `jvm_args` fields.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the Java profiles and active profile fields are updated in place.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// settings.normalize_java_profiles();
    /// ```
    pub fn normalize_java_profiles(&mut self) {
        if self.java_profiles.is_empty() {
            let has_legacy = self
                .java_path
                .as_deref()
                .is_some_and(|path| !path.trim().is_empty())
                || !self.jvm_args.trim().is_empty();
            if has_legacy {
                self.java_profiles.push(JavaProfile {
                    id: "java-21".into(),
                    name: "Java 21".into(),
                    major: 21,
                    path: self.java_path.clone(),
                    jvm_args: self.jvm_args.clone(),
                });
            }
        }
        if self.java_profiles.is_empty() {
            self.active_java_profile = None;
            self.java_path = None;
            self.jvm_args.clear();
            return;
        }
        let active_valid = self
            .active_java_profile
            .as_deref()
            .is_some_and(|id| self.java_profiles.iter().any(|profile| profile.id == id));
        if !active_valid {
            self.active_java_profile = Some(self.java_profiles[0].id.clone());
        }
        if let Some(active) = self
            .java_profiles
            .iter()
            .find(|profile| Some(&profile.id) == self.active_java_profile.as_ref())
        {
            self.java_path = active.path.clone();
            self.jvm_args = active.jvm_args.clone();
        }
    }
}

#[derive(Deserialize)]
#[serde(default)]
struct AppSettingsRepr {
    language: String,
    theme: ThemeId,
    java_path: Option<String>,
    width: u32,
    height: u32,
    jvm_args: String,
    auto_open_console: bool,
    verify_every_launch: bool,
    java_profiles: Option<Vec<JavaProfile>>,
    active_java_profile: Option<String>,
}

impl Default for AppSettingsRepr {
    /// Creates an empty deserialization representation backed by default settings.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// An [`AppSettingsRepr`] populated from [`AppSettings::default`] with no Java profiles.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let repr = AppSettingsRepr::default();
    /// ```
    fn default() -> Self {
        let defaults = AppSettings::default();
        AppSettingsRepr {
            language: defaults.language,
            theme: defaults.theme,
            java_path: defaults.java_path,
            width: defaults.width,
            height: defaults.height,
            jvm_args: defaults.jvm_args,
            auto_open_console: defaults.auto_open_console,
            verify_every_launch: defaults.verify_every_launch,
            java_profiles: None,
            active_java_profile: None,
        }
    }
}

impl From<AppSettingsRepr> for AppSettings {
    /// Converts a deserialized representation into normalized app settings.
    ///
    /// # Arguments
    ///
    /// * `repr` - Raw deserialized settings representation.
    ///
    /// # Returns
    ///
    /// An [`AppSettings`] with Java profiles normalized and synchronized.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let settings: AppSettings = repr.into();
    /// ```
    fn from(repr: AppSettingsRepr) -> Self {
        let mut settings = AppSettings {
            language: repr.language,
            theme: repr.theme,
            java_path: repr.java_path,
            width: repr.width,
            height: repr.height,
            jvm_args: repr.jvm_args,
            auto_open_console: repr.auto_open_console,
            verify_every_launch: repr.verify_every_launch,
            java_profiles: repr.java_profiles.unwrap_or_default(),
            active_java_profile: repr.active_java_profile,
        };
        settings.normalize_java_profiles();
        settings
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_settings_have_english_and_one_java_profile() {
        let settings = AppSettings::default();
        assert_eq!(settings.language, "en");
        assert_eq!(settings.java_profiles.len(), 1);
        assert_eq!(settings.active_java_profile.as_deref(), Some("java-21"));
        assert_eq!(settings.java_profiles[0].path, settings.java_path);
        assert_eq!(settings.java_profiles[0].jvm_args, settings.jvm_args);
    }

    #[test]
    fn theme_defaults_oled_and_roundtrips() {
        let legacy: AppSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(legacy.theme, ThemeId::Oled);

        let mut settings = AppSettings::default();
        settings.theme = ThemeId::Light;
        let encoded = serde_json::to_string(&settings).unwrap();
        assert!(encoded.contains("\"theme\":\"light\""));
        let decoded: AppSettings = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded.theme, ThemeId::Light);
    }

    #[test]
    fn verify_every_launch_defaults_off_and_roundtrips() {
        let settings = AppSettings::default();
        assert!(!settings.verify_every_launch);
        let legacy: AppSettings = serde_json::from_str("{}").unwrap();
        assert!(!legacy.verify_every_launch);

        let mut settings = AppSettings::default();
        settings.verify_every_launch = true;
        let encoded = serde_json::to_string(&settings).unwrap();
        let decoded: AppSettings = serde_json::from_str(&encoded).unwrap();
        assert!(decoded.verify_every_launch);
    }

    #[test]
    fn legacy_settings_without_java_profiles_migrate_from_top_level_fields() {
        let json = r#"{
            "java_path": "/custom/bin/java",
            "jvm_args": "-Xmx4G"
        }"#;
        let settings: AppSettings = serde_json::from_str(json).unwrap();
        assert_eq!(settings.java_profiles.len(), 1);
        assert_eq!(settings.java_profiles[0].path.as_deref(), Some("/custom/bin/java"));
        assert_eq!(settings.java_profiles[0].jvm_args, "-Xmx4G");
        assert_eq!(settings.java_path.as_deref(), Some("/custom/bin/java"));
        assert_eq!(settings.active_java_profile.as_deref(), Some("java-21"));
    }

    #[test]
    fn explicit_empty_java_profiles_stay_empty() {
        let json = r#"{
            "java_path": null,
            "jvm_args": "",
            "java_profiles": [],
            "active_java_profile": null
        }"#;
        let settings: AppSettings = serde_json::from_str(json).unwrap();
        assert!(settings.java_profiles.is_empty());
        assert_eq!(settings.active_java_profile, None);
        let encoded = serde_json::to_string(&settings).unwrap();
        let decoded: AppSettings = serde_json::from_str(&encoded).unwrap();
        assert!(decoded.java_profiles.is_empty());
    }

    #[test]
    fn java_profiles_roundtrip_independently() {
        let mut settings = AppSettings::default();
        let mut second = JavaProfile::new("java-17", "Java 17", 17, Some("/jdk17/bin/java".into()));
        second.jvm_args = "-Xmx2G".into();
        settings.java_profiles.push(second);
        settings.active_java_profile = Some("java-17".into());
        settings.normalize_java_profiles();
        let json = serde_json::to_string(&settings).unwrap();
        let decoded: AppSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, settings);
        assert_eq!(decoded.java_path.as_deref(), Some("/jdk17/bin/java"));
    }
}
