use std::sync::atomic::AtomicBool;

use less_core::LogLevel;
use less_error::Result;
use less_minecraft::AuthInfo;

/// Receives auth progress messages so the launcher can display them in Console/Logs.
pub trait AuthObserver {
    /// Records one authentication log line.
    ///
    /// # Arguments
    ///
    /// * `level` - Severity level of the log message.
    /// * `message` - Log line text to record.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the observer records or forwards the message.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// observer.log(LogLevel::Info, "[Auth] Signed in");
    /// ```
    fn log(&self, level: LogLevel, message: &str);
}

/// Observer used when no logger is attached.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoopAuthObserver;

impl AuthObserver for NoopAuthObserver {
    /// Discards an authentication log line.
    ///
    /// # Arguments
    ///
    /// * `_level` - Severity level of the ignored message.
    /// * `_message` - Log line text that is discarded.
    ///
    /// # Returns
    ///
    /// Nothing is returned; this observer has no side effects.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use less_auth::{AuthObserver, NoopAuthObserver};
    /// # use less_core::LogLevel;
    /// NoopAuthObserver.log(LogLevel::Info, "ignored");
    /// ```
    fn log(&self, _level: LogLevel, _message: &str) {}
}

/// Strategy trait implemented by every account authenticator.
pub trait AccountAuthenticator {
    /// Resolves this account into Minecraft launch credentials.
    ///
    /// # Arguments
    ///
    /// * `cancel` - Atomic flag checked to abort authentication.
    /// * `observer` - Observer receiving authentication progress logs.
    ///
    /// # Returns
    ///
    /// `Ok` Minecraft auth info for launching, or an error when authentication fails.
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
    ///
    /// # Arguments
    ///
    /// * `username` - Offline player username.
    /// * `uuid` - Offline player UUID string.
    ///
    /// # Returns
    ///
    /// An `OfflineAuthenticator` storing the converted credentials.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use less_auth::OfflineAuthenticator;
    /// let auth = OfflineAuthenticator::new("Steve", "00000000-0000-0000-0000-000000000000");
    /// ```
    pub fn new(username: impl Into<String>, uuid: impl Into<String>) -> Self {
        OfflineAuthenticator {
            username: username.into(),
            uuid: uuid.into(),
        }
    }
}

impl AccountAuthenticator for OfflineAuthenticator {
    /// Returns offline Minecraft credentials for the stored username and UUID.
    ///
    /// # Arguments
    ///
    /// * `_cancel` - Cancellation flag, ignored for offline authentication.
    /// * `_observer` - Progress observer, ignored because offline auth is immediate.
    ///
    /// # Returns
    ///
    /// Always `Ok` with offline auth info for the stored username and UUID.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let info = auth.authenticate(&cancel, &observer)?;
    /// ```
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
    ///
    /// # Arguments
    ///
    /// * `username` - Minecraft username for the account.
    /// * `uuid` - Minecraft player UUID string.
    /// * `access_token` - Already-issued Minecraft access token.
    /// * `xuid` - Xbox user id associated with the account.
    /// * `client_id` - Microsoft OAuth client id used for the token.
    ///
    /// # Returns
    ///
    /// A `MicrosoftAccountAuthenticator` storing the converted fields.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use less_auth::MicrosoftAccountAuthenticator;
    /// let auth = MicrosoftAccountAuthenticator::new("Steve", "uuid", "token", "xuid", "client");
    /// ```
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
    /// Returns Minecraft auth info built from the stored Microsoft access token.
    ///
    /// # Arguments
    ///
    /// * `_cancel` - Cancellation flag, ignored for token reuse.
    /// * `_observer` - Progress observer, ignored because no network calls are made.
    ///
    /// # Returns
    ///
    /// Always `Ok` with Microsoft auth info carrying username, UUID, token, xuid and client id.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let info = auth.authenticate(&cancel, &observer)?;
    /// ```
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
