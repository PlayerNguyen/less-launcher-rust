use less_core::{Account, AccountKind};

/// Microsoft OAuth endpoints used by the device-code flow.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MicrosoftAuthConfig {
    pub client_id: String,
    pub device_code_url: String,
    pub token_url: String,
    pub xbox_live_url: String,
    pub xsts_url: String,
    pub minecraft_login_url: String,
    pub minecraft_profile_url: String,
}

impl Default for MicrosoftAuthConfig {
    fn default() -> Self {
        MicrosoftAuthConfig {
            client_id: std::env::var("LESS_LAUNCHER_MS_CLIENT_ID").unwrap_or_default(),
            device_code_url: "https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode"
                .into(),
            token_url: "https://login.microsoftonline.com/consumers/oauth2/v2.0/token".into(),
            xbox_live_url: "https://user.auth.xboxlive.com/user/authenticate".into(),
            xsts_url: "https://xsts.auth.xboxlive.com/xsts/authorize".into(),
            minecraft_login_url: "https://api.minecraftservices.com/authentication/login_with_xbox"
                .into(),
            minecraft_profile_url: "https://api.minecraftservices.com/minecraft/profile".into(),
        }
    }
}

/// How the player authenticates for this launch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LaunchAuth {
    /// Offline-mode credentials.
    Offline { username: String, uuid: String },
    /// Already-authenticated Microsoft/Xbox/Minecraft account.
    Microsoft {
        username: String,
        uuid: String,
        access_token: String,
        refresh_token: String,
        xuid: String,
        client_id: String,
        /// Unix timestamp (seconds) when `access_token` expires; `0` if unknown.
        expires_at: u64,
    },
    /// Start the Microsoft device-code flow on the worker thread and log the user code.
    MicrosoftDeviceFlow,
}

impl LaunchAuth {
    /// Builds offline credentials for a username/uuid pair.
    pub fn offline(username: impl Into<String>, uuid: impl Into<String>) -> Self {
        LaunchAuth::Offline {
            username: username.into(),
            uuid: uuid.into(),
        }
    }

    /// Builds Microsoft credentials from a persisted account.
    pub fn microsoft(account: &Account) -> Self {
        LaunchAuth::Microsoft {
            username: account.username.clone(),
            uuid: account.uuid.clone(),
            access_token: account.access_token.clone(),
            refresh_token: account.refresh_token.clone(),
            xuid: account.xuid.clone(),
            client_id: account.client_id.clone(),
            expires_at: account.token_expires_at,
        }
    }
}

/// Maps a persisted account to the launch auth mode.
///
/// Offline accounts use their stored username/UUID. Microsoft accounts reuse persisted
/// tokens when available and only fall back to the device-code flow when no token exists.
pub fn auth_for_account(account: &Account) -> LaunchAuth {
    match account.kind {
        AccountKind::Offline => LaunchAuth::offline(account.username.clone(), account.uuid.clone()),
        AccountKind::Microsoft => {
            if account.access_token.trim().is_empty() && account.refresh_token.trim().is_empty() {
                LaunchAuth::MicrosoftDeviceFlow
            } else {
                LaunchAuth::microsoft(account)
            }
        }
    }
}
