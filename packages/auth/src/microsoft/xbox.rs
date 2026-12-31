use less_error::{Error, Result};

use super::responses::{MinecraftLoginResponse, MinecraftProfile, XboxAuthResponse};
use super::types::{XboxLiveRequest, XboxRequestProperties, XstsProperties, XstsRequest};
use super::MicrosoftAuthenticator;

impl MicrosoftAuthenticator {
    /// Exchanges an OAuth access token for an Xbox Live token.
    ///
    /// # Arguments
    ///
    /// * `ms_access_token` - A Microsoft OAuth access token from the device-code flow.
    ///
    /// # Returns
    ///
    /// The parsed [`XboxAuthResponse`] containing the Xbox Live token, or an error on failure.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let xbox = authenticator.authenticate_xbox_live(&token.access_token)?;
    /// ```
    pub fn authenticate_xbox_live(&self, ms_access_token: &str) -> Result<XboxAuthResponse> {
        let request = XboxLiveRequest {
            properties: XboxRequestProperties {
                auth_method: "RPS".into(),
                site_name: "user.auth.xboxlive.com".into(),
                rps_ticket: format!("d={ms_access_token}"),
            },
            relying_party: "http://auth.xboxlive.com".into(),
            token_type: "JWT".into(),
        };
        let body = self.client.post_json(
            &self.config.xbox_live_url,
            &serde_json::to_value(&request)?,
            &[],
        )?;
        Ok(serde_json::from_str(&body)?)
    }

    /// Exchanges an Xbox Live token for an XSTS token.
    ///
    /// # Arguments
    ///
    /// * `xbox_token` - The Xbox Live token returned by [`Self::authenticate_xbox_live`].
    ///
    /// # Returns
    ///
    /// The parsed [`XboxAuthResponse`] containing the XSTS token and claims, or an error when no
    /// token is returned or an XSTS error is reported.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let xsts = authenticator.authenticate_xsts(&xbox.token)?;
    /// ```
    pub fn authenticate_xsts(&self, xbox_token: &str) -> Result<XboxAuthResponse> {
        let request = XstsRequest {
            properties: XstsProperties {
                sandbox_id: "RETAIL".into(),
                user_tokens: vec![xbox_token.to_string()],
            },
            relying_party: "rp://api.minecraftservices.com/".into(),
            token_type: "JWT".into(),
        };
        let body = self.client.post_json(
            &self.config.xsts_url,
            &serde_json::to_value(&request)?,
            &[],
        )?;
        let response: XboxAuthResponse = serde_json::from_str(&body)?;
        if response.token.is_empty() || response.xerr.is_some() {
            return Err(Error::Http(format!(
                "XSTS authorization failed: {}",
                response
                    .message
                    .as_deref()
                    .unwrap_or("no token returned")
            )));
        }
        Ok(response)
    }

    /// Exchanges an XSTS token for a Minecraft services access token.
    ///
    /// # Arguments
    ///
    /// * `uhs` - The Xbox user hash from the XSTS/Xbox claims.
    /// * `xsts_token` - The XSTS token returned by [`Self::authenticate_xsts`].
    ///
    /// # Returns
    ///
    /// The parsed [`MinecraftLoginResponse`] with the Minecraft access token, or an error when the
    /// login fails.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let minecraft = authenticator.authenticate_minecraft(uhs, &xsts.token)?;
    /// ```
    pub fn authenticate_minecraft(
        &self,
        uhs: &str,
        xsts_token: &str,
    ) -> Result<MinecraftLoginResponse> {
        let body = self.client.post_json(
            &self.config.minecraft_login_url,
            &serde_json::json!({
                "identityToken": format!("XBL3.0 x={uhs};{xsts_token}")
            }),
            &[],
        )?;
        let response: MinecraftLoginResponse = serde_json::from_str(&body)?;
        if response.access_token.is_empty() {
            return Err(Error::Http(format!(
                "Minecraft login failed: {}",
                response
                    .error_message
                    .as_deref()
                    .or(response.error.as_deref())
                    .unwrap_or("no access token returned")
            )));
        }
        Ok(response)
    }

    /// Fetches the Minecraft profile (username + UUID) for a services token.
    ///
    /// # Arguments
    ///
    /// * `minecraft_access_token` - The Minecraft services access token to send as a bearer token.
    ///
    /// # Returns
    ///
    /// The [`MinecraftProfile`] with the player's `name` and `id`, or an error on failure.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let profile = authenticator.fetch_profile(&minecraft.access_token)?;
    /// println!("Playing as {}", profile.name);
    /// ```
    pub fn fetch_profile(&self, minecraft_access_token: &str) -> Result<MinecraftProfile> {
        self.client
            .get_json_with_bearer::<MinecraftProfile>(
                &self.config.minecraft_profile_url,
                minecraft_access_token,
            )
    }
}
