//! Blocking HTTP client shared by Less Launcher packages.
//!
//! Provides small metadata JSON/text requests, form posts for OAuth-style flows, bearer-authenticated
//! JSON fetches and streaming download responses. Never call these methods from the UI thread.

use std::time::Duration;

use less_error::{Error, Result};
use less_hasher::{HashAlgorithm, matches_hex};

/// Timeout for small metadata calls.
const METADATA_TIMEOUT: Duration = Duration::from_secs(60);
/// Overall timeout for large downloads.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(30 * 60);

/// Blocking HTTP client shared by launch workers. Never use from the UI thread.
#[derive(Clone)]
pub struct HttpClient {
    metadata_agent: ureq::Agent,
    download_agent: ureq::Agent,
}

impl Default for HttpClient {
    fn default() -> Self {
        Self::new()
    }
}

impl HttpClient {
    pub fn new() -> Self {
        let metadata_agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(METADATA_TIMEOUT))
            .timeout_connect(Some(Duration::from_secs(15)))
            .http_status_as_error(false)
            .build()
            .into();
        let download_agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(DOWNLOAD_TIMEOUT))
            .timeout_connect(Some(Duration::from_secs(15)))
            .build()
            .into();
        HttpClient {
            metadata_agent,
            download_agent,
        }
    }

    /// Fetches a small text/JSON document, failing on non-2xx status.
    pub fn get_text(&self, url: &str) -> Result<String> {
        let mut response = self
            .metadata_agent
            .get(url)
            .call()
            .map_err(|err| Error::Http(format!("GET {url}: {err}")))?;
        read_success_body(&mut response, url)
    }

    /// Fetches JSON and verifies an optional SHA1/size against the raw body bytes.
    pub fn get_json_verified<T: serde::de::DeserializeOwned>(
        &self,
        url: &str,
        expected_sha1: Option<&str>,
        expected_size: Option<u64>,
    ) -> Result<T> {
        let body = self.get_text(url)?;
        let bytes = body.as_bytes();
        if let Some(size) = expected_size
            && bytes.len() as u64 != size
        {
            return Err(Error::InvalidInput(format!(
                "size mismatch for {url}: expected {size}, got {}",
                bytes.len()
            )));
        }
        if let Some(expected) = expected_sha1.filter(|sha| !sha.trim().is_empty()) {
            let actual = less_hasher::digest(HashAlgorithm::Sha1, bytes);
            if !matches_hex(&actual, expected) {
                return Err(Error::InvalidInput(format!(
                    "sha1 mismatch for {url}: expected {expected}, got {actual}"
                )));
            }
        }
        Ok(serde_json::from_str(&body)?)
    }

    pub fn post_form(&self, url: &str, form: &[(&str, &str)]) -> Result<String> {
        let mut response = self
            .metadata_agent
            .post(url)
            .send_form(form.iter().copied())
            .map_err(|err| Error::Http(format!("POST {url}: {err}")))?;
        read_success_body(&mut response, url)
    }

    /// POST form and return the status code and body regardless of HTTP error status.
    pub fn post_form_status(
        &self,
        url: &str,
        form: &[(&str, &str)],
    ) -> Result<(u16, String)> {
        let mut response = self
            .metadata_agent
            .post(url)
            .send_form(form.iter().copied())
            .map_err(|err| Error::Http(format!("POST {url}: {err}")))?;
        let status = response.status().as_u16();
        let body = response
            .body_mut()
            .read_to_string()
            .map_err(|err| Error::Http(format!("POST {url}: {err}")))?;
        Ok((status, body))
    }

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

    /// Starts a streaming GET for large downloads using the long download timeout.
    pub fn get_download(&self, url: &str) -> Result<ureq::http::Response<ureq::Body>> {
        self.download_agent
            .get(url)
            .call()
            .map_err(|err| Error::Http(format!("GET {url}: {err}")))
    }
}

fn read_success_body(response: &mut ureq::http::Response<ureq::Body>, url: &str) -> Result<String> {
    let status = response.status().as_u16();
    let body = response
        .body_mut()
        .read_to_string()
        .map_err(|err| Error::Http(format!("GET {url}: {err}")))?;
    if !(200..300).contains(&status) {
        return Err(Error::Http(format!("{url} returned HTTP {status}: {body}")));
    }
    Ok(body)
}
