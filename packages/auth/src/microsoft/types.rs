use serde::{Deserialize, Serialize};

/// OAuth device-code response from Microsoft Identity Platform.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct DeviceCodeResponse {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    #[serde(default)]
    pub expires_in: u64,
    #[serde(default)]
    pub interval: u64,
    #[serde(default)]
    pub message: String,
}

/// OAuth token response (success or pending/error payload).
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct MicrosoftTokenResponse {
    #[serde(default)]
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: String,
    #[serde(default)]
    pub expires_in: u64,
    #[serde(default)]
    pub token_type: String,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub error_description: Option<String>,
}

impl MicrosoftTokenResponse {
    /// Reports whether the token response contains a non-empty access token.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// `true` when `access_token` is non-empty, otherwise `false`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// if response.is_success() {
    ///     println!("token received");
    /// }
    /// ```
    pub fn is_success(&self) -> bool {
        !self.access_token.is_empty()
    }

    /// Creates an all-empty token response used as a placeholder before filling fields.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A [`MicrosoftTokenResponse`] with empty strings, zero expiry and no errors.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let token = MicrosoftTokenResponse {
    ///     access_token: "abc".into(),
    ///     ..MicrosoftTokenResponse::default_with_placeholder()
    /// };
    /// ```
    pub(super) fn default_with_placeholder() -> Self {
        MicrosoftTokenResponse {
            access_token: String::new(),
            refresh_token: String::new(),
            expires_in: 0,
            token_type: String::new(),
            error: None,
            error_description: None,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub(super) struct XboxRequestProperties {
    #[serde(rename = "AuthMethod")]
    pub(super) auth_method: String,
    #[serde(rename = "SiteName")]
    pub(super) site_name: String,
    #[serde(rename = "RpsTicket")]
    pub(super) rps_ticket: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(super) struct XboxLiveRequest {
    #[serde(rename = "Properties")]
    pub(super) properties: XboxRequestProperties,
    #[serde(rename = "RelyingParty")]
    pub(super) relying_party: String,
    #[serde(rename = "TokenType")]
    pub(super) token_type: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(super) struct XstsProperties {
    #[serde(rename = "SandboxId")]
    pub(super) sandbox_id: String,
    #[serde(rename = "UserTokens")]
    pub(super) user_tokens: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(super) struct XstsRequest {
    #[serde(rename = "Properties")]
    pub(super) properties: XstsProperties,
    #[serde(rename = "RelyingParty")]
    pub(super) relying_party: String,
    #[serde(rename = "TokenType")]
    pub(super) token_type: String,
}
