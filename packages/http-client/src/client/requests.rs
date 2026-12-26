use less_error::{Error, Result};

use super::{HttpClient, read_success_body};

impl HttpClient {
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
    pub fn get_download(&self, url: &str) -> Result<ureq::http::Response<ureq::Body>> {
        self.download_agent
            .get(url)
            .call()
            .map_err(|err| Error::Http(format!("GET {url}: {err}")))
    }
}
