use std::sync::atomic::AtomicBool;

use less_error::Result;
use less_http_client::HttpClient;
use less_minecraft::AuthInfo;

use crate::{
    AccountAuthenticator, AuthObserver, LaunchAuth, MicrosoftAccountAuthenticator,
    MicrosoftAuthConfig, MicrosoftAuthenticator, OfflineAuthenticator,
};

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
            refresh_token,
            xuid,
            client_id,
            expires_at,
        } => Box::new(MicrosoftAccountAuthenticator::from_persisted(
            client.clone(),
            microsoft.clone(),
            username.clone(),
            uuid.clone(),
            access_token.clone(),
            refresh_token.clone(),
            xuid.clone(),
            client_id.clone(),
            *expires_at,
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
