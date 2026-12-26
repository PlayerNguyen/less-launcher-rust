//! Data types for launcher configuration.

use std::path::PathBuf;

use less_core::ThemeId;
use serde::{Deserialize, Serialize};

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
    /// Whether to open the Logs view automatically on launch.
    pub auto_open_console: bool,
    /// Re-hash all cached game files on every launch (default off).
    pub verify_every_launch: bool,
    /// Default RAM allocation in gigabytes (clamped to `2..=16`).
    pub default_ram_gb: u8,
    /// Root `.minecraft` directory containing versions, libraries, assets and instances.
    pub root_dir: PathBuf,
}

/// Handle to a JSON config file on disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigStore {
    pub(crate) path: PathBuf,
}

pub use less_core::AppPlatform;
