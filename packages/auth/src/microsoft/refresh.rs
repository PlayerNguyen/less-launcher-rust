use std::sync::atomic::{AtomicBool, Ordering};

use less_error::{Error, Result};

use super::responses::MicrosoftSession;
use super::types::MicrosoftTokenResponse;
use super::{MicrosoftAuthenticator, check_cancelled};

impl MicrosoftAuthenticator {
    /// Exchanges an OAuth refresh token for a fresh Microsoft token response.
    pub fn refresh_token_grant(
        &self,
        refresh_token: &str,
        cancel: &AtomicBool,
    ) -> Result<MicrosoftTokenResponse> {
        let client_id = self.require_client_id()?;
        check_cancelled(|| cancel.load(Ordering::SeqCst))?;
        let (status, response) = self.post_token_form(
            &[
                ("grant_type", "refresh_token"),
                ("refresh_token", refresh_token),
                ("scope", "XboxLive.signin offline_access"),
            ],
            client_id,
        )?;
        if (200..300).contains(&status) && response.is_success() {
            return Ok(response);
        }
        Err(Error::Http(format!(
            "Microsoft token refresh failed ({status} {}): {}",
            response.error.as_deref().unwrap_or(""),
            response
                .error_description
                .as_deref()
                .unwrap_or("")
        )))
    }

    /// Completes Xbox -> XSTS -> Minecraft -> profile from a stored refresh token.
    pub fn refresh_session(
        &self,
        refresh_token: &str,
        cancel: &AtomicBool,
    ) -> Result<MicrosoftSession> {
        let token = self.refresh_token_grant(refresh_token, cancel)?;
        let mut session = self.session_from_ms_token(token, cancel)?;
        if session.refresh_token.is_empty() {
            session.refresh_token = refresh_token.to_string();
        }
        Ok(session)
    }
}
