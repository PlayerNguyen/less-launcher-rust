use std::sync::atomic::{AtomicBool, Ordering};

use less_error::{Error, Result};

use super::responses::MicrosoftSession;
use super::types::{DeviceCodeResponse, MicrosoftTokenResponse};
use super::{MicrosoftAuthenticator, check_cancelled};

impl MicrosoftAuthenticator {
    /// Completes the entire device-code flow, invoking `on_code` so the worker/UI can display the
    /// verification URL and user code while polling.
    ///
    /// # Arguments
    ///
    /// * `on_code` - Callback invoked once with the device-code response so the UI can show the
    ///   verification URL and user code.
    /// * `cancel` - Cancellation flag checked during polling.
    ///
    /// # Returns
    ///
    /// The authenticated [`MicrosoftSession`], or an error when the flow is cancelled or fails.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let session = authenticator.authenticate_device_code(
    ///     |device| println!("Enter {} at {}", device.user_code, device.verification_uri),
    ///     &cancel,
    /// )?;
    /// ```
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
    ///
    /// # Arguments
    ///
    /// * `token` - The Microsoft OAuth token response carrying an access token and refresh token.
    /// * `cancel` - Cancellation flag checked between authentication steps.
    ///
    /// # Returns
    ///
    /// A [`MicrosoftSession`] populated from the Minecraft profile and tokens, or an error when any
    /// step fails or the flow is cancelled.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let session = authenticator.session_from_ms_token(token, &cancel)?;
    /// println!("Signed in as {}", session.username);
    /// ```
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
    ///
    /// # Arguments
    ///
    /// * `access_token` - An already-issued Microsoft OAuth access token to exchange.
    ///
    /// # Returns
    ///
    /// The authenticated [`MicrosoftSession`], or an error when the downstream steps fail.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let session = authenticator.finish_with_ms_token("eyJ...")?;
    /// ```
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
