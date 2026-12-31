use std::sync::atomic::AtomicBool;

use less_core::LogLevel;
use less_error::{Error, Result};
use less_http_client::HttpClient;
use less_minecraft::AuthInfo;

use crate::{AccountAuthenticator, AuthObserver, MicrosoftAuthConfig};

mod device_code;
mod responses;
mod session;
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
    /// Creates a Microsoft authenticator with the given HTTP client and auth config.
    ///
    /// # Arguments
    ///
    /// * `client` - HTTP client used for Microsoft/Xbox/Minecraft requests.
    /// * `config` - OAuth endpoints and client id configuration.
    ///
    /// # Returns
    ///
    /// A `MicrosoftAuthenticator` ready to run the device-code flow.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let auth = MicrosoftAuthenticator::new(client, config);
    /// ```
    pub fn new(client: HttpClient, config: MicrosoftAuthConfig) -> Self {
        MicrosoftAuthenticator { client, config }
    }

    /// Returns the Microsoft auth configuration used by this authenticator.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A shared reference to the stored `MicrosoftAuthConfig`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let config = auth.config();
    /// ```
    pub fn config(&self) -> &MicrosoftAuthConfig {
        &self.config
    }

    /// Returns the trimmed Microsoft client id, failing when it is not configured.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The trimmed client id on success, or an invalid-input error when it is empty.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let client_id = auth.require_client_id()?;
    /// ```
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

/// Checks a cancellation predicate and returns an error when it reports cancellation.
///
/// # Arguments
///
/// * `cancelled` - Predicate invoked once to test whether the launch was cancelled.
///
/// # Returns
///
/// `Ok(())` when not cancelled, or a cancellation error otherwise.
///
/// # Examples
///
/// ```rust,ignore
/// check_cancelled(|| cancel.load(Ordering::Relaxed))?;
/// ```
pub(super) fn check_cancelled(cancelled: impl FnOnce() -> bool) -> Result<()> {
    if cancelled() {
        Err(Error::Other(CANCELLED_MESSAGE.to_string()))
    } else {
        Ok(())
    }
}

impl AccountAuthenticator for MicrosoftAuthenticator {
    /// Runs the Microsoft device-code sign-in flow and returns Minecraft auth credentials.
    ///
    /// # Arguments
    ///
    /// * `cancel` - Atomic flag checked to abort the flow when the launch is cancelled.
    /// * `observer` - Observer receiving progress log messages for the user.
    ///
    /// # Returns
    ///
    /// `Ok` Minecraft auth info with username, UUID, access token, xuid and client id, or an
    /// error when configuration, network or sign-in steps fail.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let info = authenticator.authenticate(&cancel, &observer)?;
    /// ```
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
