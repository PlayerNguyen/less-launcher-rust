use std::io::Read;

use less_error::{Error, Result};

use super::HttpClient;
use super::cache_meta::header_value;

/// Raw conditional GET response returned by [`HttpClient::get_conditional`].
#[derive(Clone, Debug)]
pub struct ConditionalResponse {
    /// Numeric HTTP response status.
    pub status: u16,
    /// Response payload bytes; empty for `304 Not Modified`.
    pub body: Vec<u8>,
    /// Response `ETag` validator, when present.
    pub etag: Option<String>,
    /// Response `Last-Modified` validator, when present.
    pub last_modified: Option<String>,
    /// Response `Cache-Control` directives, when present.
    pub cache_control: Option<String>,
    /// Response `Content-Type`, when present.
    pub content_type: Option<String>,
}

impl HttpClient {
    /// Sends a conditional GET and reads at most `max_bytes` response bytes.
    ///
    /// # Arguments
    ///
    /// * `url` - Absolute URL to fetch.
    /// * `etag` - Optional cached ETag sent as `If-None-Match`.
    /// * `last_modified` - Optional cached Last-Modified sent as `If-Modified-Since`.
    /// * `max_bytes` - Maximum allowed response body size.
    ///
    /// # Returns
    ///
    /// A [`ConditionalResponse`] containing status, headers and body bytes, or an error on
    /// transport failure or oversized bodies.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let response = client.get_conditional(url, Some(etag), None, 8 * 1024 * 1024)?;
    /// ```
    pub fn get_conditional(
        &self,
        url: &str,
        etag: Option<&str>,
        last_modified: Option<&str>,
        max_bytes: usize,
    ) -> Result<ConditionalResponse> {
        let mut request = self.metadata_agent.get(url);
        if let Some(value) = etag.map(str::trim).filter(|value| !value.is_empty()) {
            request = request.header("If-None-Match", value);
        }
        if let Some(value) = last_modified
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            request = request.header("If-Modified-Since", value);
        }
        let mut response = request
            .call()
            .map_err(|err| Error::Http(format!("GET {url}: {err}")))?;
        let status = response.status().as_u16();
        let etag = header_value(&response, "etag");
        let last_modified = header_value(&response, "last-modified");
        let cache_control = header_value(&response, "cache-control");
        let content_type = header_value(&response, "content-type");
        let mut body = Vec::new();
        if status != 304 {
            let mut reader = response.body_mut().as_reader();
            let mut buffer = [0u8; 16 * 1024];
            loop {
                let read = reader
                    .read(&mut buffer)
                    .map_err(|err| Error::Http(format!("GET {url}: {err}")))?;
                if read == 0 {
                    break;
                }
                if body.len() + read > max_bytes {
                    return Err(Error::Http(format!(
                        "{url}: response exceeds {max_bytes} bytes"
                    )));
                }
                body.extend_from_slice(&buffer[..read]);
            }
        }
        Ok(ConditionalResponse {
            status,
            body,
            etag,
            last_modified,
            cache_control,
            content_type,
        })
    }
}
