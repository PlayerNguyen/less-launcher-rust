use less_error::{Error, Result};

use super::HttpClient;
use super::cache_meta::{CachedText, cache_policy, header_value, now_unix};
use super::read_success_body;

impl HttpClient {
    /// Fetches text with cache lookup, conditional revalidation and response storage.
    /// # Arguments
    /// * `url` - Absolute URL to fetch.
    /// * `headers` - Extra request headers.
    /// # Returns
    /// The cached or fresh response body, or an HTTP error.
    /// # Examples
    /// ```rust,ignore
    /// let body = client.get_text_cached(url, headers)?;
    /// ```
    pub(super) fn get_text_cached(&self, url: &str, headers: &[(&str, &str)]) -> Result<String> {
        let authenticated = headers
            .iter()
            .any(|(name, _)| name.eq_ignore_ascii_case("authorization"));
        if authenticated {
            return self.get_text_uncached(url, headers);
        }
        let key = self.cache.key_for(url, headers);
        let cached = self.cache.load(&key);
        let now = now_unix();
        if let Some(entry) = cached.as_ref()
            && entry.expires_at > now
        {
            return Ok(entry.body.clone());
        }
        let mut request = self.metadata_agent.get(url);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        if let Some(entry) = cached.as_ref() {
            if let Some(etag) = entry.etag.as_deref() {
                request = request.header("If-None-Match", etag);
            }
            if let Some(last_modified) = entry.last_modified.as_deref() {
                request = request.header("If-Modified-Since", last_modified);
            }
        }
        let mut response = request
            .call()
            .map_err(|err| Error::Http(format!("GET {url}: {err}")))?;
        let status = response.status().as_u16();
        let etag = header_value(&response, "etag");
        let last_modified = header_value(&response, "last-modified");
        let cache_control = header_value(&response, "cache-control");
        if status == 304 {
            let Some(entry) = cached else {
                return Err(Error::Http(format!(
                    "{url} returned HTTP 304 without a cached response"
                )));
            };
            let policy = cache_policy(cache_control.as_deref(), now_unix());
            if !policy.no_store {
                self.cache.store(
                    &key,
                    &CachedText {
                        body: entry.body.clone(),
                        etag: etag.or(entry.etag),
                        last_modified: last_modified.or(entry.last_modified),
                        expires_at: policy.expires_at,
                    },
                );
            }
            return Ok(entry.body);
        }
        let body = read_success_body(&mut response, url)?;
        let policy = cache_policy(cache_control.as_deref(), now_unix());
        if !policy.no_store {
            self.cache.store(
                &key,
                &CachedText {
                    body: body.clone(),
                    etag,
                    last_modified,
                    expires_at: policy.expires_at,
                },
            );
        }
        Ok(body)
    }

    /// Fetches text directly without reading or writing the cache.
    /// # Arguments
    /// * `url` - Absolute URL to fetch.
    /// * `headers` - Extra request headers.
    /// # Returns
    /// The fresh response body, or an HTTP error.
    /// # Examples
    /// ```rust,ignore
    /// let body = client.get_text_uncached(url, headers)?;
    /// ```
    pub(super) fn get_text_uncached(&self, url: &str, headers: &[(&str, &str)]) -> Result<String> {
        let mut request = self.metadata_agent.get(url);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let mut response = request
            .call()
            .map_err(|err| Error::Http(format!("GET {url}: {err}")))?;
        read_success_body(&mut response, url)
    }
}
