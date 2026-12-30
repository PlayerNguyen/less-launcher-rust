use std::sync::atomic::AtomicBool;

use less_core::LogLevel;
use less_error::{Error, Result};
use less_http_client::HttpClient;
use less_minecraft::AuthInfo;

use crate::{
    AuthObserver, MicrosoftAuthConfig, MicrosoftAuthenticator,
};

/// Authenticator for a persisted Microsoft/Minecraft token that can refresh itself.
#[derive(Clone)]
pub struct MicrosoftAccountAuthenticator {
    username: String,
    uuid: String,
    access_token: String,
    refresh_token: String,
    xuid: String,
    client_id: String,
    expires_at: u64,
    client: Option<HttpClient>,
    config: Option<MicrosoftAuthConfig>,
}

impl MicrosoftAccountAuthenticator {
    /// Creates an authenticator from already-issued Microsoft account fields without refresh.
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
            refresh_token: String::new(),
            xuid: xuid.into(),
            client_id: client_id.into(),
            expires_at: 0,
            client: None,
            config: None,
        }
    }

    /// Creates an authenticator backed by persisted credentials and refresh support.
    #[allow(clippy::too_many_arguments)]
    pub fn from_persisted(
        client: HttpClient,
        config: MicrosoftAuthConfig,
        username: impl Into<String>,
        uuid: impl Into<String>,
        access_token: impl Into<String>,
        refresh_token: impl Into<String>,
        xuid: impl Into<String>,
        client_id: impl Into<String>,
        expires_at: u64,
    ) -> Self {
        MicrosoftAccountAuthenticator {
            username: username.into(),
            uuid: uuid.into(),
            access_token: access_token.into(),
            refresh_token: refresh_token.into(),
            xuid: xuid.into(),
            client_id: client_id.into(),
            expires_at,
            client: Some(client),
            config: Some(config),
        }
    }

    fn authenticator(&self) -> Option<MicrosoftAuthenticator> {
        Some(MicrosoftAuthenticator::new(
            self.client.clone()?,
            self.config.clone()?,
        ))
    }

    fn client_id(&self) -> String {
        if !self.client_id.trim().is_empty() {
            self.client_id.clone()
        } else {
            self.config
                .as_ref()
                .map(|config| config.client_id.clone())
                .unwrap_or_default()
        }
    }

    fn info(&self, username: String, uuid: String, token: &str, xuid: String) -> AuthInfo {
        let mut info = AuthInfo::microsoft(username, uuid, token.to_string());
        info.xuid = xuid;
        info.client_id = self.client_id();
        info
    }

    fn token_is_fresh(&self, now: u64) -> bool {
        !self.access_token.is_empty()
            && (self.expires_at == 0 || self.expires_at > now.saturating_add(60))
    }

    fn refresh(&self, cancel: &AtomicBool, observer: &dyn AuthObserver) -> Result<AuthInfo> {
        let Some(authenticator) = self.authenticator() else {
            return Err(Error::InvalidInput(
                "Microsoft account cannot refresh without HTTP configuration".into(),
            ));
        };
        observer.log(LogLevel::Info, "[Auth] Refreshing Microsoft session...");
        let session = authenticator.refresh_session(&self.refresh_token, cancel)?;
        observer.log(
            LogLevel::Info,
            &format!("[Auth] Refreshed Microsoft session for {}", session.username),
        );
        let xuid = if session.xuid.is_empty() {
            self.xuid.clone()
        } else {
            session.xuid
        };
        Ok(self.info(
            session.username,
            session.uuid,
            &session.access_token,
            xuid,
        ))
    }
}

mod authenticate;

#[cfg(test)]
#[path = "test_stored.rs"]
mod tests;
