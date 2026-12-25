use std::sync::atomic::AtomicBool;

use less_core::LogLevel;
use less_error::Result;
use less_minecraft::AuthInfo;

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

#[cfg(test)]
#[path = "test_strategy.rs"]
mod tests;
