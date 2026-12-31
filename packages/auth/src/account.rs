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
    /// Creates the default Microsoft auth configuration from environment and endpoint constants.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A `MicrosoftAuthConfig` with the client id read from `LESS_LAUNCHER_MS_CLIENT_ID` and
    /// default Microsoft/Xbox/Minecraft endpoints.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let config = MicrosoftAuthConfig::default();
    /// ```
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
        xuid: String,
        client_id: String,
    },
    /// Start the Microsoft device-code flow on the worker thread and log the user code.
    MicrosoftDeviceFlow,
}

impl LaunchAuth {
    /// Builds offline credentials for a username/uuid pair.
    ///
    /// # Arguments
    ///
    /// * `username` - Player username to use for offline launches.
    /// * `uuid` - Player UUID string paired with the username.
    ///
    /// # Returns
    ///
    /// A `LaunchAuth::Offline` variant containing the converted username and UUID.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use less_auth::LaunchAuth;
    /// let auth = LaunchAuth::offline("Steve", "00000000-0000-0000-0000-000000000000");
    /// ```
    pub fn offline(username: impl Into<String>, uuid: impl Into<String>) -> Self {
        LaunchAuth::Offline {
            username: username.into(),
            uuid: uuid.into(),
        }
    }
}

/// Maps a persisted account to the launch auth mode.
///
/// Offline accounts use their stored username/UUID. Microsoft accounts enter the device-code
/// flow (no tokens are persisted by the current profile store).
///
/// # Arguments
///
/// * `account` - Persisted account whose kind, username and UUID determine the auth mode.
///
/// # Returns
///
/// `LaunchAuth::Offline` with stored credentials, or `LaunchAuth::MicrosoftDeviceFlow`.
///
/// # Examples
///
/// ```rust,ignore
/// let auth = auth_for_account(&account);
/// ```
pub fn auth_for_account(account: &Account) -> LaunchAuth {
    match account.kind {
        AccountKind::Offline => LaunchAuth::offline(account.username.clone(), account.uuid.clone()),
        AccountKind::Microsoft => LaunchAuth::MicrosoftDeviceFlow,
    }
}
