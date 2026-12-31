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
    /// Minecraft services access token for Microsoft profiles.
    pub access_token: String,
    /// Microsoft OAuth refresh token for Microsoft profiles.
    pub refresh_token: String,
    /// Xbox user id for Microsoft profiles, when known.
    pub xuid: String,
    /// OAuth client id used to obtain the persisted tokens.
    pub client_id: String,
    /// Unix timestamp (seconds) when the Minecraft access token expires; `0` if unknown.
    pub token_expires_at: u64,
}

impl Default for Profile {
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
            access_token: String::new(),
            refresh_token: String::new(),
            xuid: String::new(),
            client_id: String::new(),
            token_expires_at: 0,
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
