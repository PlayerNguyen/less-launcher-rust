use std::thread;
use std::time::Duration;

use std::sync::atomic::{AtomicBool, Ordering};

use less_error::{Error, Result};

use super::types::{DeviceCodeResponse, MicrosoftTokenResponse};
use super::{MicrosoftAuthenticator, check_cancelled};

impl MicrosoftAuthenticator {
    /// Requests a device code; the returned codes are shown to the player.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A [`DeviceCodeResponse`] with the device code, user code and verification URI, or an error
    /// when the HTTP request or JSON decoding fails.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let device = authenticator.request_device_code()?;
    /// println!("Visit {} and enter {}", device.verification_uri, device.user_code);
    /// ```
    pub fn request_device_code(&self) -> Result<DeviceCodeResponse> {
        let client_id = self.require_client_id()?;
        let body = self.client.post_form(
            &self.config.device_code_url,
            &[("client_id", client_id), ("scope", "XboxLive.signin offline_access")],
        )?;
        Ok(serde_json::from_str(&body)?)
    }

    /// Polls the token endpoint once.
    ///
    /// # Arguments
    ///
    /// * `device_code` - The device code returned by [`Self::request_device_code`].
    ///
    /// # Returns
    ///
    /// A [`MicrosoftTokenResponse`] for a successful or still-pending (`authorization_pending` /
    /// `slow_down`) response, or an error for other OAuth failures.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let token = authenticator.poll_token(&device.device_code)?;
    /// if token.is_success() {
    ///     println!("Signed in");
    /// }
    /// ```
    pub fn poll_token(&self, device_code: &str) -> Result<MicrosoftTokenResponse> {
        let client_id = self.require_client_id()?;
        let (status, body) = self.client.post_form_status(
            &self.config.token_url,
            &[
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                ("client_id", client_id),
                ("device_code", device_code),
            ],
        )?;
        let response: MicrosoftTokenResponse = serde_json::from_str(&body).map_err(|_| {
            Error::Http(format!(
                "token endpoint returned HTTP {status} with invalid JSON: {body}"
            ))
        })?;
        if (200..300).contains(&status) && response.is_success() {
            return Ok(response);
        }
        let code = response.error.as_deref().unwrap_or("");
        if matches!(code, "authorization_pending" | "slow_down") {
            return Ok(response);
        }
        Err(Error::Http(format!(
            "Microsoft device sign-in failed ({status} {}): {}",
            code,
            response.error_description.as_deref().unwrap_or(body.as_str())
        )))
    }

    /// Blocks on the worker thread until the player finishes the device-code sign-in.
    ///
    /// # Arguments
    ///
    /// * `device` - The device-code response describing the interval, expiry and device code.
    /// * `cancel` - Cancellation flag polled between iterations; when set, the wait stops with an
    ///   error.
    ///
    /// # Returns
    ///
    /// The successful [`MicrosoftTokenResponse`], or an error when cancelled, expired or failed.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let token = authenticator.wait_for_device_token(&device, &cancel)?;
    /// ```
    pub fn wait_for_device_token(
        &self,
        device: &DeviceCodeResponse,
        cancel: &AtomicBool,
    ) -> Result<MicrosoftTokenResponse> {
        let interval = Duration::from_secs(device.interval.max(1));
        let deadline = std::time::Instant::now() + Duration::from_secs(device.expires_in.max(60));
        loop {
            check_cancelled(|| cancel.load(Ordering::SeqCst))?;
            let token = self.poll_token(&device.device_code)?;
            if token.is_success() {
                return Ok(token);
            }
            if std::time::Instant::now() >= deadline {
                return Err(Error::Http(
                    "Microsoft device sign-in expired before completion".into(),
                ));
            }
            let mut slept = Duration::ZERO;
            while slept < interval {
                check_cancelled(|| cancel.load(Ordering::SeqCst))?;
                let slice = Duration::from_millis(100).min(interval - slept);
                thread::sleep(slice);
                slept += slice;
            }
        }
    }
}
