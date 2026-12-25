//! Account authentication for offline and Microsoft device-code flows.
//!
//! Authentication is built on the [`AccountAuthenticator`] strategy trait so each account kind
//! (offline credentials, already-issued Microsoft tokens and the Microsoft device-code flow) is a
//! separate, interchangeable implementation. The Microsoft flow performs:
//! device code -> OAuth token -> Xbox Live -> XSTS -> Minecraft services token -> profile.

use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use less_core::{Account, AccountKind, LogLevel};
use less_error::{Error, Result};
use less_http_client::HttpClient;
use less_minecraft::AuthInfo;
use serde::{Deserialize, Serialize};

/// Error message used when authentication was cancelled by the user.
const CANCELLED_MESSAGE: &str = "launch cancelled";

fn check_cancelled(cancelled: impl FnOnce() -> bool) -> Result<()> {
    if cancelled() {
        Err(Error::Other(CANCELLED_MESSAGE.to_string()))
    } else {
        Ok(())
    }
}

/// Receives auth progress messages so the launcher can display them in Console/Logs.
pub trait AuthObserver {
    /// Records one authentication log line.
    fn log(&self, level: LogLevel, message: &str);
}

/// Observer used when no logger is attached.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoopAuthObserver;

impl AuthObserver for NoopAuthObserver {
    fn log(&self, _level: LogLevel, _message: &str) {}
}

/// Strategy trait implemented by every account authenticator.
pub trait AccountAuthenticator {
    /// Resolves this account into Minecraft launch credentials.
    fn authenticate(
        &self,
        cancel: &AtomicBool,
        observer: &dyn AuthObserver,
    ) -> Result<AuthInfo>;
}

/// Offline-mode authenticator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OfflineAuthenticator {
    username: String,
    uuid: String,
}

impl OfflineAuthenticator {
    /// Creates an offline authenticator for a username and player UUID.
    pub fn new(username: impl Into<String>, uuid: impl Into<String>) -> Self {
        OfflineAuthenticator {
            username: username.into(),
            uuid: uuid.into(),
        }
    }
}

impl AccountAuthenticator for OfflineAuthenticator {
    fn authenticate(
        &self,
        _cancel: &AtomicBool,
        _observer: &dyn AuthObserver,
    ) -> Result<AuthInfo> {
        Ok(AuthInfo::offline(self.username.clone(), self.uuid.clone()))
    }
}

/// Authenticator for an already-issued Microsoft/Minecraft token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MicrosoftAccountAuthenticator {
    username: String,
    uuid: String,
    access_token: String,
    xuid: String,
    client_id: String,
}

impl MicrosoftAccountAuthenticator {
    /// Creates an authenticator from persisted Microsoft account fields.
    pub fn new(
        username: impl Into<String>,
        uuid: impl Into<String>,
        access_token: impl Into<String>,
        xuid: impl Into<String>,
        client_id: impl Into<String>,
    ) -> Self {
        MicrosoftAccountAuthenticator {
            username: username.into(),
            uuid: uuid.into(),
            access_token: access_token.into(),
            xuid: xuid.into(),
            client_id: client_id.into(),
        }
    }
}

impl AccountAuthenticator for MicrosoftAccountAuthenticator {
    fn authenticate(
        &self,
        _cancel: &AtomicBool,
        _observer: &dyn AuthObserver,
    ) -> Result<AuthInfo> {
        let mut info = AuthInfo::microsoft(
            self.username.clone(),
            self.uuid.clone(),
            self.access_token.clone(),
        );
        info.xuid = self.xuid.clone();
        info.client_id = self.client_id.clone();
        Ok(info)
    }
}

/// OAuth device-code response from Microsoft Identity Platform.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct DeviceCodeResponse {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    #[serde(default)]
    pub expires_in: u64,
    #[serde(default)]
    pub interval: u64,
    #[serde(default)]
    pub message: String,
}

/// OAuth token response (success or pending/error payload).
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct MicrosoftTokenResponse {
    #[serde(default)]
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: String,
    #[serde(default)]
    pub expires_in: u64,
    #[serde(default)]
    pub token_type: String,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub error_description: Option<String>,
}

impl MicrosoftTokenResponse {
    pub fn is_success(&self) -> bool {
        !self.access_token.is_empty()
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
struct XboxRequestProperties {
    #[serde(rename = "AuthMethod")]
    auth_method: String,
    #[serde(rename = "SiteName")]
    site_name: String,
    #[serde(rename = "RpsTicket")]
    rps_ticket: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct XboxLiveRequest {
    #[serde(rename = "Properties")]
    properties: XboxRequestProperties,
    #[serde(rename = "RelyingParty")]
    relying_party: String,
    #[serde(rename = "TokenType")]
    token_type: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct XstsProperties {
    #[serde(rename = "SandboxId")]
    sandbox_id: String,
    #[serde(rename = "UserTokens")]
    user_tokens: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct XstsRequest {
    #[serde(rename = "Properties")]
    properties: XstsProperties,
    #[serde(rename = "RelyingParty")]
    relying_party: String,
    #[serde(rename = "TokenType")]
    token_type: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct XboxClaims {
    #[serde(default)]
    pub uhs: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct XboxDisplayClaims {
    #[serde(default)]
    pub xui: Vec<XboxClaims>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct XboxAuthResponse {
    #[serde(rename = "Token", default)]
    pub token: String,
    #[serde(rename = "DisplayClaims", default)]
    pub display_claims: Option<XboxDisplayClaims>,
    #[serde(rename = "XErr", default)]
    pub xerr: Option<u64>,
    #[serde(default)]
    pub message: Option<String>,
}

impl XboxAuthResponse {
    pub fn user_hash(&self) -> Option<&str> {
        self.display_claims
            .as_ref()?
            .xui
            .first()
            .map(|claims| claims.uhs.as_str())
            .filter(|uhs| !uhs.is_empty())
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct MinecraftLoginResponse {
    #[serde(default)]
    pub access_token: String,
    #[serde(default)]
    pub expires_in: u64,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub error_message: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct MinecraftProfile {
    pub id: String,
    pub name: String,
}

/// Completed Microsoft/Minecraft authenticated session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MicrosoftSession {
    pub username: String,
    pub uuid: String,
    pub access_token: String,
    pub refresh_token: String,
    pub xuid: String,
    pub user_type: String,
}

/// Performs the Microsoft device-code/ Xbox/ Minecraft authentication steps.
#[derive(Clone)]
pub struct MicrosoftAuthenticator {
    client: HttpClient,
    config: MicrosoftAuthConfig,
}

impl MicrosoftAuthenticator {
    pub fn new(client: HttpClient, config: MicrosoftAuthConfig) -> Self {
        MicrosoftAuthenticator { client, config }
    }

    pub fn config(&self) -> &MicrosoftAuthConfig {
        &self.config
    }

    fn require_client_id(&self) -> Result<&str> {
        let client_id = self.config.client_id.trim();
        if client_id.is_empty() {
            return Err(Error::InvalidInput(
                "Microsoft client id is not configured (set LESS_LAUNCHER_MS_CLIENT_ID)".into(),
            ));
        }
        Ok(client_id)
    }

    /// Requests a device code; the returned codes are shown to the player.
    pub fn request_device_code(&self) -> Result<DeviceCodeResponse> {
        let client_id = self.require_client_id()?;
        let body = self.client.post_form(
            &self.config.device_code_url,
            &[("client_id", client_id), ("scope", "XboxLive.signin offline_access")],
        )?;
        Ok(serde_json::from_str(&body)?)
    }

    /// Polls the token endpoint once.
    pub fn poll_token(&self, device_code: &str) -> Result<MicrosoftTokenResponse> {
        let client_id = self.require_client_id()?;
        let (status, body) = self.client.post_form_status(
            &self.config.token_url,
            &[
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                ("client_id", client_id),
                ("device_code", device_code),
            ],
        )?;
        let response: MicrosoftTokenResponse = serde_json::from_str(&body).map_err(|_| {
            Error::Http(format!(
                "token endpoint returned HTTP {status} with invalid JSON: {body}"
            ))
        })?;
        if (200..300).contains(&status) && response.is_success() {
            return Ok(response);
        }
        let code = response.error.as_deref().unwrap_or("");
        if matches!(code, "authorization_pending" | "slow_down") {
            return Ok(response);
        }
        Err(Error::Http(format!(
            "Microsoft device sign-in failed ({status} {}): {}",
            code,
            response.error_description.as_deref().unwrap_or(body.as_str())
        )))
    }

    /// Blocks on the worker thread until the player finishes the device-code sign-in.
    pub fn wait_for_device_token(
        &self,
        device: &DeviceCodeResponse,
        cancel: &AtomicBool,
    ) -> Result<MicrosoftTokenResponse> {
        let interval = Duration::from_secs(device.interval.max(1));
        let deadline = std::time::Instant::now() + Duration::from_secs(device.expires_in.max(60));
        loop {
            check_cancelled(|| cancel.load(Ordering::SeqCst))?;
            let token = self.poll_token(&device.device_code)?;
            if token.is_success() {
                return Ok(token);
            }
            if std::time::Instant::now() >= deadline {
                return Err(Error::Http(
                    "Microsoft device sign-in expired before completion".into(),
                ));
            }
            // Sleep in short slices so cancellation stays responsive.
            let mut slept = Duration::ZERO;
            while slept < interval {
                check_cancelled(|| cancel.load(Ordering::SeqCst))?;
                let slice = Duration::from_millis(100).min(interval - slept);
                thread::sleep(slice);
                slept += slice;
            }
        }
    }

    /// Exchanges an OAuth access token for an Xbox Live token.
    pub fn authenticate_xbox_live(&self, ms_access_token: &str) -> Result<XboxAuthResponse> {
        let request = XboxLiveRequest {
            properties: XboxRequestProperties {
                auth_method: "RPS".into(),
                site_name: "user.auth.xboxlive.com".into(),
                rps_ticket: format!("d={ms_access_token}"),
            },
            relying_party: "http://auth.xboxlive.com".into(),
            token_type: "JWT".into(),
        };
        let body = self.client.post_json(
            &self.config.xbox_live_url,
            &serde_json::to_value(&request)?,
            &[],
        )?;
        Ok(serde_json::from_str(&body)?)
    }

    /// Exchanges an Xbox Live token for an XSTS token.
    pub fn authenticate_xsts(&self, xbox_token: &str) -> Result<XboxAuthResponse> {
        let request = XstsRequest {
            properties: XstsProperties {
                sandbox_id: "RETAIL".into(),
                user_tokens: vec![xbox_token.to_string()],
            },
            relying_party: "rp://api.minecraftservices.com/".into(),
            token_type: "JWT".into(),
        };
        let body = self.client.post_json(
            &self.config.xsts_url,
            &serde_json::to_value(&request)?,
            &[],
        )?;
        let response: XboxAuthResponse = serde_json::from_str(&body)?;
        if response.token.is_empty() || response.xerr.is_some() {
            return Err(Error::Http(format!(
                "XSTS authorization failed: {}",
                response
                    .message
                    .as_deref()
                    .unwrap_or("no token returned")
            )));
        }
        Ok(response)
    }

    /// Exchanges an XSTS token for a Minecraft services access token.
    pub fn authenticate_minecraft(
        &self,
        uhs: &str,
        xsts_token: &str,
    ) -> Result<MinecraftLoginResponse> {
        let body = self.client.post_json(
            &self.config.minecraft_login_url,
            &serde_json::json!({
                "identityToken": format!("XBL3.0 x={uhs};{xsts_token}")
            }),
            &[],
        )?;
        let response: MinecraftLoginResponse = serde_json::from_str(&body)?;
        if response.access_token.is_empty() {
            return Err(Error::Http(format!(
                "Minecraft login failed: {}",
                response
                    .error_message
                    .as_deref()
                    .or(response.error.as_deref())
                    .unwrap_or("no access token returned")
            )));
        }
        Ok(response)
    }

    /// Fetches the Minecraft profile (username + UUID) for a services token.
    pub fn fetch_profile(&self, minecraft_access_token: &str) -> Result<MinecraftProfile> {
        self.client
            .get_json_with_bearer::<MinecraftProfile>(
                &self.config.minecraft_profile_url,
                minecraft_access_token,
            )
    }

    /// Completes the entire device-code flow, invoking `on_code` so the worker/UI can display the
    /// verification URL and user code while polling.
    pub fn authenticate_device_code<F>(
        &self,
        mut on_code: F,
        cancel: &AtomicBool,
    ) -> Result<MicrosoftSession>
    where
        F: FnMut(&DeviceCodeResponse),
    {
        let device = self.request_device_code()?;
        on_code(&device);
        let token = self.wait_for_device_token(&device, cancel)?;
        self.session_from_ms_token(token, cancel)
    }

    /// Completes Xbox -> XSTS -> Minecraft -> profile from an OAuth token response.
    pub fn session_from_ms_token(
        &self,
        token: MicrosoftTokenResponse,
        cancel: &AtomicBool,
    ) -> Result<MicrosoftSession> {
        check_cancelled(|| cancel.load(Ordering::SeqCst))?;
        let xbox = self.authenticate_xbox_live(&token.access_token)?;
        if xbox.token.is_empty() {
            return Err(Error::Http("Xbox Live authentication returned no token".into()));
        }
        check_cancelled(|| cancel.load(Ordering::SeqCst))?;
        let xsts = self.authenticate_xsts(&xbox.token)?;
        let uhs = xsts
            .user_hash()
            .or_else(|| xbox.user_hash())
            .ok_or_else(|| Error::InvalidInput("Xbox response missing user hash".into()))?;
        check_cancelled(|| cancel.load(Ordering::SeqCst))?;
        let minecraft = self.authenticate_minecraft(uhs, &xsts.token)?;
        check_cancelled(|| cancel.load(Ordering::SeqCst))?;
        let profile = self.fetch_profile(&minecraft.access_token)?;
        Ok(MicrosoftSession {
            username: profile.name,
            uuid: profile.id,
            access_token: minecraft.access_token,
            refresh_token: token.refresh_token,
            xuid: String::new(),
            user_type: "msa".into(),
        })
    }

    /// Convenience helper used by tests/mock servers: completes from an already-issued token.
    pub fn finish_with_ms_token(&self, access_token: &str) -> Result<MicrosoftSession> {
        let cancel = AtomicBool::new(false);
        self.session_from_ms_token(
            MicrosoftTokenResponse {
                access_token: access_token.to_string(),
                ..MicrosoftTokenResponse::default_with_placeholder()
            },
            &cancel,
        )
    }
}

impl AccountAuthenticator for MicrosoftAuthenticator {
    fn authenticate(
        &self,
        cancel: &AtomicBool,
        observer: &dyn AuthObserver,
    ) -> Result<AuthInfo> {
        observer.log(
            LogLevel::Info,
            "[Auth] Starting Microsoft device-code sign-in...",
        );
        let session = self.authenticate_device_code(
            |device| {
                observer.log(
                    LogLevel::Warn,
                    &format!(
                        "[Auth] Open {} and enter code {} (expires in {}s)",
                        device.verification_uri, device.user_code, device.expires_in
                    ),
                );
            },
            cancel,
        )?;
        observer.log(
            LogLevel::Info,
            &format!("[Auth] Signed in as {} ({})", session.username, session.uuid),
        );
        let mut info = AuthInfo::microsoft(session.username, session.uuid, session.access_token);
        info.client_id = self.config.client_id.clone();
        info.xuid = session.xuid;
        Ok(info)
    }
}

impl MicrosoftTokenResponse {
    fn default_with_placeholder() -> Self {
        MicrosoftTokenResponse {
            access_token: String::new(),
            refresh_token: String::new(),
            expires_in: 0,
            token_type: String::new(),
            error: None,
            error_description: None,
        }
    }
}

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
        xuid: String,
        client_id: String,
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
}

/// Selects the matching [`AccountAuthenticator`] strategy and resolves `auth` into launch fields.
pub fn resolve_auth(
    client: &HttpClient,
    auth: &LaunchAuth,
    microsoft: &MicrosoftAuthConfig,
    cancel: &AtomicBool,
    observer: &dyn AuthObserver,
) -> Result<AuthInfo> {
    let authenticator: Box<dyn AccountAuthenticator> = match auth {
        LaunchAuth::Offline { username, uuid } => {
            Box::new(OfflineAuthenticator::new(username.clone(), uuid.clone()))
        }
        LaunchAuth::Microsoft {
            username,
            uuid,
            access_token,
            xuid,
            client_id,
        } => Box::new(MicrosoftAccountAuthenticator::new(
            username.clone(),
            uuid.clone(),
            access_token.clone(),
            xuid.clone(),
            client_id.clone(),
        )),
        LaunchAuth::MicrosoftDeviceFlow => Box::new(MicrosoftAuthenticator::new(
            client.clone(),
            microsoft.clone(),
        )),
    };
    authenticator.authenticate(cancel, observer)
}

/// Maps a persisted account to the launch auth mode.
///
/// Offline accounts use their stored username/UUID. Microsoft accounts enter the device-code
/// flow (no tokens are persisted by the current profile store).
pub fn auth_for_account(account: &Account) -> LaunchAuth {
    match account.kind {
        AccountKind::Offline => LaunchAuth::offline(account.username.clone(), account.uuid.clone()),
        AccountKind::Microsoft => LaunchAuth::MicrosoftDeviceFlow,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[derive(Default)]
    struct RecordingObserver {
        lines: Mutex<Vec<String>>,
    }

    impl AuthObserver for RecordingObserver {
        fn log(&self, _level: LogLevel, message: &str) {
            self.lines.lock().unwrap().push(message.to_string());
        }
    }

    #[test]
    fn offline_auth_builds_legacy_auth_info() {
        let observer = RecordingObserver::default();
        let info = resolve_auth(
            &HttpClient::new(),
            &LaunchAuth::offline("Steve", "uuid-steve"),
            &MicrosoftAuthConfig::default(),
            &AtomicBool::new(false),
            &observer,
        )
        .unwrap();
        assert_eq!(info.username, "Steve");
        assert_eq!(info.uuid, "uuid-steve");
        assert_eq!(info.user_type, "legacy");
        assert_eq!(info.access_token, "0");
    }

    #[test]
    fn microsoft_auth_builds_msa_auth_info() {
        let observer = RecordingObserver::default();
        let info = resolve_auth(
            &HttpClient::new(),
            &LaunchAuth::Microsoft {
                username: "Alex".into(),
                uuid: "uuid-alex".into(),
                access_token: "token".into(),
                xuid: "xuid-1".into(),
                client_id: "client".into(),
            },
            &MicrosoftAuthConfig::default(),
            &AtomicBool::new(false),
            &observer,
        )
        .unwrap();
        assert_eq!(info.user_type, "msa");
        assert_eq!(info.access_token, "token");
        assert_eq!(info.xuid, "xuid-1");
        assert_eq!(info.client_id, "client");
    }

    #[test]
    fn offline_authenticator_is_usable_as_strategy() {
        let authenticator: Box<dyn AccountAuthenticator> =
            Box::new(OfflineAuthenticator::new("Steve", "uuid-steve"));
        let info = authenticator
            .authenticate(&AtomicBool::new(false), &NoopAuthObserver)
            .unwrap();
        assert_eq!(info.username, "Steve");
    }

    #[test]
    fn device_flow_requires_client_id() {
        let mut config = MicrosoftAuthConfig::default();
        config.client_id.clear();
        let authenticator = MicrosoftAuthenticator::new(HttpClient::new(), config);
        let err = authenticator.request_device_code().unwrap_err();
        assert!(err.to_string().contains("client id"));
    }

    #[test]
    fn xbox_response_extracts_user_hash() {
        let response: XboxAuthResponse = serde_json::from_value(serde_json::json!({
            "Token": "xbl-token",
            "DisplayClaims": { "xui": [{ "uhs": "uhs-123" }] }
        }))
        .unwrap();
        assert_eq!(response.user_hash(), Some("uhs-123"));
    }
}
