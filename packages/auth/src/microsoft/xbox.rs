use less_error::{Error, Result};

use super::responses::{MinecraftLoginResponse, MinecraftProfile, XboxAuthResponse};
use super::types::{XboxLiveRequest, XboxRequestProperties, XstsProperties, XstsRequest};
use super::MicrosoftAuthenticator;

impl MicrosoftAuthenticator {
    /// Exchanges an OAuth access token for an Xbox Live token.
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
    pub fn fetch_profile(&self, minecraft_access_token: &str) -> Result<MinecraftProfile> {
        self.client
            .get_json_with_bearer::<MinecraftProfile>(
                &self.config.minecraft_profile_url,
                minecraft_access_token,
            )
    }
}
