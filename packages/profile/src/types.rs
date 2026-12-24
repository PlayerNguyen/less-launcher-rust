//! Data types for player profiles.

use std::path::PathBuf;

use less_core::{AccountKind, AppSettings};
use serde::{Deserialize, Serialize};

/// Account kind stored with a profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProfileKind {
    /// Microsoft account.
    Microsoft,
    /// Offline/local profile.
    Offline,
}

impl ProfileKind {
    /// Converts a `less-core` account kind into a profile kind.
    pub const fn from_account_kind(kind: AccountKind) -> Self {
        match kind {
            AccountKind::Microsoft => ProfileKind::Microsoft,
            AccountKind::Offline => ProfileKind::Offline,
        }
    }

    /// Converts back to a `less-core` account kind.
    pub const fn to_account_kind(self) -> AccountKind {
        match self {
            ProfileKind::Microsoft => AccountKind::Microsoft,
            ProfileKind::Offline => AccountKind::Offline,
        }
    }
}

/// One player profile.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    /// Stable profile id (also used for the profile's own instance folder, TODO).
    pub id: String,
    /// Player name shown in the launcher.
    pub username: String,
    /// Account kind (Microsoft or Offline).
    pub kind: ProfileKind,
    /// Player UUID used for launch arguments.
    pub uuid: String,
    /// Path to the profile's own instances directory.
    ///
    /// TODO: per-profile instance storage/lifecycle is not implemented yet; this field is
    /// persisted so the layout is ready when instances become profile-scoped.
    pub instances_dir: Option<PathBuf>,
    /// Settings owned by this profile (Java, JVM args, window size, console behaviour).
    ///
    /// Missing `settings` in older `profile.json` files fall back to [`AppSettings::default`].
    pub settings: AppSettings,
}

impl Default for Profile {
    fn default() -> Self {
        Profile {
            id: String::new(),
            username: String::new(),
            kind: ProfileKind::Offline,
            uuid: String::new(),
            instances_dir: None,
            settings: AppSettings::default(),
        }
    }
}

/// Persisted content of `profile.json`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfileData {
    /// Id of the currently active profile.
    pub active: Option<String>,
    /// All saved profiles.
    pub profiles: Vec<Profile>,
}

/// Handle to the `profile.json` file on disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileStore {
    pub(crate) path: PathBuf,
}
