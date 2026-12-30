use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use less_core::LogLevel;
use less_error::{Error, Result};
use less_minecraft::AuthInfo;

use super::MicrosoftAccountAuthenticator;
use crate::{AccountAuthenticator, AuthObserver};

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn is_unauthorized(error: &Error) -> bool {
    matches!(error, Error::Http(message) if message.contains("HTTP 401"))
}

impl AccountAuthenticator for MicrosoftAccountAuthenticator {
    fn authenticate(
        &self,
        cancel: &AtomicBool,
        observer: &dyn AuthObserver,
    ) -> Result<AuthInfo> {
        if cancel.load(Ordering::SeqCst) {
            return Err(Error::Other("launch cancelled".into()));
        }
        let now = unix_now();
        if let Some(authenticator) = self.authenticator() {
            if self.token_is_fresh(now) && (self.expires_at > 0 || !self.refresh_token.is_empty()) {
                match authenticator.fetch_profile(&self.access_token) {
                    Ok(profile) => {
                        return Ok(self.info(
                            profile.name,
                            profile.id,
                            &self.access_token,
                            self.xuid.clone(),
                        ));
                    }
                    Err(error) if is_unauthorized(&error) && !self.refresh_token.is_empty() => {
                        observer.log(
                            LogLevel::Warn,
                            "[Auth] Stored Microsoft token was rejected; refreshing...",
                        );
                        return self.refresh(cancel, observer);
                    }
                    Err(error) => return Err(error),
                }
            }
            if !self.refresh_token.is_empty() {
                return self.refresh(cancel, observer);
            }
        }
        if self.access_token.is_empty() {
            return Err(Error::InvalidInput(
                "Microsoft account has no access token; sign in again".into(),
            ));
        }
        Ok(self.info(
            self.username.clone(),
            self.uuid.clone(),
            &self.access_token,
            self.xuid.clone(),
        ))
    }
}
