use less_error::{Error, Result};

use super::types::MicrosoftTokenResponse;
use super::MicrosoftAuthenticator;

impl MicrosoftAuthenticator {
    /// Posts an OAuth token form and decodes the JSON response.
    pub(super) fn post_token_form(
        &self,
        form: &[(&str, &str)],
        client_id: &str,
    ) -> Result<(u16, MicrosoftTokenResponse)> {
        let mut fields = Vec::with_capacity(form.len() + 1);
        fields.extend_from_slice(form);
        fields.push(("client_id", client_id));
        let (status, body) = self.client.post_form_status(&self.config.token_url, &fields)?;
        let response: MicrosoftTokenResponse = serde_json::from_str(&body).map_err(|_| {
            Error::Http(format!(
                "token endpoint returned HTTP {status} with invalid JSON: {body}"
            ))
        })?;
        Ok((status, response))
    }
}
