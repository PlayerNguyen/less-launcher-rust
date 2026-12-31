//! Data types for player profiles.

use std::path::PathBuf;

use less_core::{AccountKind, AppSettings, Instance};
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
    ///
    /// # Arguments
    ///
    /// * `kind` - Core account kind (`Microsoft` or `Offline`).
    ///
    /// # Returns
    ///
    /// The matching [`ProfileKind`].
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let kind = ProfileKind::from_account_kind(AccountKind::Offline);
    /// ```
    pub const fn from_account_kind(kind: AccountKind) -> Self {
        match kind {
            AccountKind::Microsoft => ProfileKind::Microsoft,
            AccountKind::Offline => ProfileKind::Offline,
        }
    }

    /// Converts back to a `less-core` account kind.
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// The matching [`AccountKind`].
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let kind = ProfileKind::Offline.to_account_kind();
    /// ```
    pub const fn to_account_kind(self) -> AccountKind {
        match self {
            ProfileKind::Microsoft => AccountKind::Microsoft,
            ProfileKind::Offline => AccountKind::Offline,
        }
    }
}

/// One player profile.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    /// Stable profile id.
    pub id: String,
    /// Player name shown in the launcher.
    pub username: String,
    /// Account kind (Microsoft or Offline).
    pub kind: ProfileKind,
    /// Player UUID used for launch arguments.
    pub uuid: String,
    /// Optional custom root for this profile's instance folders.
    pub instances_dir: Option<PathBuf>,
    /// Instances owned by this profile. A profile can own any number of instances (including
    /// zero).
    pub instances: Vec<Instance>,
    /// Id of the instance selected for this profile, if any.
    pub selected_instance: Option<String>,
    /// Settings owned by this profile (Java, JVM args, window size, console behaviour).
    ///
    /// Missing `settings` in older `profile.json` files fall back to [`AppSettings::default`].
    pub settings: AppSettings,
}

impl Default for Profile {
    /// Creates an empty offline profile with default settings.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A [`Profile`] with empty id/username/uuid, offline kind, no instances and default settings.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let profile = Profile::default();
    /// ```
    fn default() -> Self {
        Profile {
            id: String::new(),
            username: String::new(),
            kind: ProfileKind::Offline,
            uuid: String::new(),
            instances_dir: None,
            instances: Vec::new(),
            selected_instance: None,
            settings: AppSettings::default(),
        }
    }
}

/// Persisted content of `profile.json`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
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
