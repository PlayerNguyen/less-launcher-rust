use std::time::Duration;

use less_error::{Error, Result};
use less_hasher::{HashAlgorithm, matches_hex};

/// Timeout for small metadata calls.
const METADATA_TIMEOUT: Duration = Duration::from_secs(60);
/// Overall timeout for large downloads.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(30 * 60);

mod cache;
mod cache_get;
mod cache_meta;
mod conditional;
mod requests;

use cache::ResponseCache;
pub use conditional::ConditionalResponse;

/// Blocking HTTP client shared by launch workers. Never use from the UI thread.
#[derive(Clone)]
pub struct HttpClient {
    metadata_agent: ureq::Agent,
    download_agent: ureq::Agent,
    cache: ResponseCache,
}

impl Default for HttpClient {
    /// Creates a default HTTP client.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// An [`HttpClient`] equivalent to [`HttpClient::new`].
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let client = HttpClient::default();
    /// ```
    fn default() -> Self {
        Self::new()
    }
}

impl HttpClient {
    /// Creates a blocking HTTP client with metadata and download agents.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A configured [`HttpClient`] with short metadata timeouts and a long download timeout.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let client = HttpClient::new();
    /// ```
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
            cache: ResponseCache::new(None),
        }
    }

    /// Creates a blocking HTTP client backed by a persistent disk metadata cache.
    ///
    /// # Arguments
    ///
    /// * `cache_dir` - Directory used to store cached GET metadata responses.
    ///
    /// # Returns
    ///
    /// A configured [`HttpClient`] that caches GET metadata requests across sessions.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let client = HttpClient::with_cache_dir("/tmp/less-http-cache");
    /// ```
    pub fn with_cache_dir(cache_dir: impl Into<std::path::PathBuf>) -> Self {
        let mut client = Self::new();
        client.cache = ResponseCache::new(Some(cache_dir.into()));
        client
    }

    /// Fetches a small text/JSON document, failing on non-2xx status.
    ///
    /// # Arguments
    ///
    /// * `url` - Absolute URL to fetch with a GET request.
    ///
    /// # Returns
    ///
    /// The response body as text, or an error on transport or non-2xx HTTP status.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let body = client.get_text("https://example.com/data.json")?;
    /// ```
    pub fn get_text(&self, url: &str) -> Result<String> {
        self.get_text_cached(url, &[])
    }

    /// Fetches JSON and verifies an optional SHA1/size against the raw body bytes.
    ///
    /// # Arguments
    ///
    /// * `url` - Absolute URL of the JSON document.
    /// * `expected_sha1` - Optional expected SHA-1 hex digest of the response body.
    /// * `expected_size` - Optional expected body length in bytes.
    ///
    /// # Returns
    ///
    /// The deserialized JSON value, or an error on HTTP failure, verification mismatch or parse
    /// error.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let manifest: VersionManifest = client.get_json_verified(url, Some(sha1), Some(size))?;
    /// ```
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

    /// Sends a form-encoded POST request and returns the response body.
    ///
    /// # Arguments
    ///
    /// * `url` - Absolute URL to post the form to.
    /// * `form` - Ordered key/value pairs to encode as `application/x-www-form-urlencoded`.
    ///
    /// # Returns
    ///
    /// The response body as text, or an error on transport or non-2xx HTTP status.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let body = client.post_form(url, &[("grant_type", "refresh_token")])?;
    /// ```
    pub fn post_form(&self, url: &str, form: &[(&str, &str)]) -> Result<String> {
        let mut response = self
            .metadata_agent
            .post(url)
            .send_form(form.iter().copied())
            .map_err(|err| Error::Http(format!("POST {url}: {err}")))?;
        read_success_body(&mut response, url)
    }

    /// POST form and return the status code and body regardless of HTTP error status.
    ///
    /// # Arguments
    ///
    /// * `url` - Absolute URL to post the form to.
    /// * `form` - Ordered key/value pairs to encode as a form body.
    ///
    /// # Returns
    ///
    /// A tuple of the numeric HTTP status code and the response body text.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let (status, body) = client.post_form_status(url, &[("code", device_code)])?;
    /// ```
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
}

/// Reads a response body and fails when the HTTP status is not successful.
///
/// # Arguments
///
/// * `response` - HTTP response whose body should be read.
/// * `url` - Request URL included in error messages.
///
/// # Returns
///
/// The response body text when the status is 2xx, or an error otherwise.
///
/// # Examples
///
/// ```rust,ignore
/// let body = read_success_body(&mut response, url)?;
/// ```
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
