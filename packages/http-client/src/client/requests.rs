use less_error::{Error, Result};

use super::{HttpClient, read_success_body};

impl HttpClient {
    /// Sends a JSON POST request with optional extra headers and returns the response body.
    ///
    /// # Arguments
    ///
    /// * `url` - Absolute URL to post the JSON body to.
    /// * `body` - JSON value serialized as the request payload.
    /// * `headers` - Extra request header name/value pairs.
    ///
    /// # Returns
    ///
    /// The response body as text, or an error on transport or non-2xx HTTP status.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let body = client.post_json(url, &payload, &[("Authorization", "Bearer token")])?;
    /// ```
    pub fn post_json(
        &self,
        url: &str,
        body: &serde_json::Value,
        headers: &[(&str, &str)],
    ) -> Result<String> {
        let mut request = self
            .metadata_agent
            .post(url)
            .header("Content-Type", "application/json");
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let mut response = request
            .header("Content-Type", "application/json")
            .send(body.to_string())
            .map_err(|err| Error::Http(format!("POST {url}: {err}")))?;
        read_success_body(&mut response, url)
    }

    /// Fetches JSON with a bearer authorization header and deserializes the response.
    ///
    /// # Arguments
    ///
    /// * `url` - Absolute URL of the JSON resource.
    /// * `token` - Bearer token sent in the `Authorization` header.
    ///
    /// # Returns
    ///
    /// The deserialized JSON value, or an error on HTTP failure or parse error.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let profile: MinecraftProfile = client.get_json_with_bearer(url, access_token)?;
    /// ```
    pub fn get_json_with_bearer<T: serde::de::DeserializeOwned>(
        &self,
        url: &str,
        token: &str,
    ) -> Result<T> {
        let mut response = self
            .metadata_agent
            .get(url)
            .header("Authorization", &format!("Bearer {token}"))
            .call()
            .map_err(|err| Error::Http(format!("GET {url}: {err}")))?;
        let body = read_success_body(&mut response, url)?;
        Ok(serde_json::from_str(&body)?)
    }

    /// Fetches a small text document with extra request headers (for example GitHub API calls).
    ///
    /// # Arguments
    ///
    /// * `url` - Absolute URL to fetch.
    /// * `headers` - Extra request header name/value pairs.
    ///
    /// # Returns
    ///
    /// The response body as text, or an error on transport or non-2xx HTTP status.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let body = client.get_text_with_headers(url, &[("User-Agent", "LessLauncher")])?;
    /// ```
    pub fn get_text_with_headers(&self, url: &str, headers: &[(&str, &str)]) -> Result<String> {
        let mut request = self.metadata_agent.get(url);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let mut response = request
            .call()
            .map_err(|err| Error::Http(format!("GET {url}: {err}")))?;
        read_success_body(&mut response, url)
    }

    /// Starts a streaming GET for large downloads using the long download timeout.
    ///
    /// # Arguments
    ///
    /// * `url` - Absolute URL of the file to download.
    ///
    /// # Returns
    ///
    /// The HTTP response whose body can be streamed, or an error when the request fails.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let response = client.get_download(file_url)?;
    /// ```
    pub fn get_download(&self, url: &str) -> Result<ureq::http::Response<ureq::Body>> {
        self.download_agent
            .get(url)
            .call()
            .map_err(|err| Error::Http(format!("GET {url}: {err}")))
    }
}
