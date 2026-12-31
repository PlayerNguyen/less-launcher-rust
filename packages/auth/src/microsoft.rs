use std::sync::atomic::AtomicBool;

use less_core::LogLevel;
use less_error::{Error, Result};
use less_http_client::HttpClient;
use less_minecraft::AuthInfo;

use crate::{AccountAuthenticator, AuthObserver, MicrosoftAuthConfig};

mod device_code;
mod refresh;
mod responses;
mod session;
mod token;
mod types;
mod xbox;

pub use responses::{
    MinecraftLoginResponse, MinecraftProfile, MicrosoftSession, XboxAuthResponse, XboxClaims,
    XboxDisplayClaims,
};
pub use types::{DeviceCodeResponse, MicrosoftTokenResponse};

pub(super) const CANCELLED_MESSAGE: &str = "launch cancelled";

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
}

pub(super) fn check_cancelled(cancelled: impl FnOnce() -> bool) -> Result<()> {
    if cancelled() {
        Err(Error::Other(CANCELLED_MESSAGE.to_string()))
    } else {
        Ok(())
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

#[cfg(test)]
#[path = "test_microsoft.rs"]
mod tests;
