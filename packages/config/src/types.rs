//! Data types for launcher configuration.

use std::path::PathBuf;

use less_core::ThemeId;
use serde::{Deserialize, Serialize};

/// Persisted update-check preferences.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdatePrefs {
    /// Whether the launcher checks GitHub Releases automatically.
    pub auto_check: bool,
    /// Hours between automatic update checks.
    pub check_interval_hours: u32,
    /// Unix timestamp of the last completed update check, if any.
    pub last_checked_at: Option<u64>,
    /// Launcher core version whose release notes were last shown.
    pub last_seen_version: String,
}

impl Default for UpdatePrefs {
    /// Creates the default update-check preferences.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// An [`UpdatePrefs`] with auto-check enabled every 24 hours and no previous check recorded.
    ///
    /// # Examples
    ///
    /// ```rust
    /// let prefs = less_config::UpdatePrefs::default();
    /// assert!(prefs.auto_check);
    /// ```
    fn default() -> Self {
        UpdatePrefs {
            auto_check: true,
            check_interval_hours: 24,
            last_checked_at: None,
            last_seen_version: String::new(),
        }
    }
}

/// Persisted launcher configuration.
///
/// Missing fields in a JSON config file fall back to [`LauncherConfig::default`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LauncherConfig {
    /// Interface language code (`vi`, `en`).
    pub language: String,
    /// Visual theme selected for the launcher.
    pub theme: ThemeId,
    /// Java executable path used when no per-instance override is set.
    ///
    /// `null` when no Java installation was found automatically.
    pub java_path: Option<String>,
    /// Default game window width in pixels.
    pub width: u32,
    /// Default game window height in pixels.
    pub height: u32,
    /// Default JVM arguments.
    pub jvm_args: String,
    /// Whether the sidebar starts in compact mode.
    pub sidebar_compact: bool,
    /// Whether to open the Logs view automatically on launch.
    pub auto_open_console: bool,
    /// Re-hash all cached game files on every launch (default off).
    pub verify_every_launch: bool,
    /// Default RAM allocation in gigabytes (clamped to `2..=16`).
    pub default_ram_gb: u8,
    /// Root `.minecraft` directory containing versions, libraries, assets and instances.
    pub root_dir: PathBuf,
    /// Launcher update preferences.
    pub updates: UpdatePrefs,
}

/// Handle to a JSON config file on disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigStore {
    pub(crate) path: PathBuf,
}

pub use less_core::AppPlatform;

#[cfg(test)]
#[path = "test_types.rs"]
mod tests;
