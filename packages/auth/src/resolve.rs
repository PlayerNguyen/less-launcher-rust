use std::sync::atomic::AtomicBool;

use less_error::Result;
use less_http_client::HttpClient;
use less_minecraft::AuthInfo;

use crate::{
    AccountAuthenticator, AuthObserver, LaunchAuth, MicrosoftAccountAuthenticator,
    MicrosoftAuthConfig, MicrosoftAuthenticator, OfflineAuthenticator,
};

/// Selects the matching [`AccountAuthenticator`] strategy and resolves `auth` into launch fields.
///
/// # Arguments
///
/// * `client` - HTTP client used for network-based authentication.
/// * `auth` - Requested launch auth mode and any stored credentials.
/// * `microsoft` - Microsoft OAuth configuration for the device-code flow.
/// * `cancel` - Atomic flag checked to abort authentication.
/// * `observer` - Observer receiving authentication progress logs.
///
/// # Returns
///
/// `Ok` resolved Minecraft auth info, or an error from the selected authenticator.
///
/// # Examples
///
/// ```rust,ignore
/// let info = resolve_auth(&client, &auth, &microsoft, &cancel, &observer)?;
/// ```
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

#[cfg(test)]
#[path = "test_resolve.rs"]
mod tests;
