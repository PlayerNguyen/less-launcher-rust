use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct XboxClaims {
    #[serde(default)]
    pub uhs: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct XboxDisplayClaims {
    #[serde(default)]
    pub xui: Vec<XboxClaims>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct XboxAuthResponse {
    #[serde(rename = "Token", default)]
    pub token: String,
    #[serde(rename = "DisplayClaims", default)]
    pub display_claims: Option<XboxDisplayClaims>,
    #[serde(rename = "XErr", default)]
    pub xerr: Option<u64>,
    #[serde(default)]
    pub message: Option<String>,
}

impl XboxAuthResponse {
    /// Extracts the Xbox user hash (`uhs`) from the first display claim.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The user hash string when display claims are present and non-empty, otherwise `None`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let response: XboxAuthResponse = serde_json::from_str(body)?;
    /// if let Some(uhs) = response.user_hash() {
    ///     println!("uhs = {uhs}");
    /// }
    /// ```
    pub fn user_hash(&self) -> Option<&str> {
        self.display_claims
            .as_ref()?
            .xui
            .first()
            .map(|claims| claims.uhs.as_str())
            .filter(|uhs| !uhs.is_empty())
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct MinecraftLoginResponse {
    #[serde(default)]
    pub access_token: String,
    #[serde(default)]
    pub expires_in: u64,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub error_message: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct MinecraftProfile {
    pub id: String,
    pub name: String,
}

/// Completed Microsoft/Minecraft authenticated session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MicrosoftSession {
    pub username: String,
    pub uuid: String,
    pub access_token: String,
    pub refresh_token: String,
    pub xuid: String,
    pub user_type: String,
}

#[cfg(test)]
#[path = "test_responses.rs"]
mod tests;
