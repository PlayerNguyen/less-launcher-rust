use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

pub(super) const DEFAULT_TTL_SECS: u64 = 300;

/// Cached text response metadata and payload persisted by [`super::cache::ResponseCache`].
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct CachedText {
    /// Response body text.
    pub body: String,
    /// Cached ETag validator, when present.
    pub etag: Option<String>,
    /// Cached Last-Modified validator, when present.
    pub last_modified: Option<String>,
    /// Unix timestamp after which the entry must be revalidated.
    pub expires_at: u64,
}

/// Parsed response cache policy derived from `Cache-Control`.
#[derive(Clone, Copy, Debug)]
pub(super) struct CachePolicy {
    /// Whether the response must not be stored.
    pub no_store: bool,
    /// Unix timestamp when the stored entry expires.
    pub expires_at: u64,
}

/// Returns the current Unix timestamp in seconds.
/// # Arguments
/// No arguments.
/// # Returns
/// Seconds since the Unix epoch, or zero when the clock is before it.
/// # Examples
/// ```rust,ignore
/// let now = now_unix();
/// ```
pub(super) fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

/// Parses `Cache-Control` directives into a cache policy with a default TTL.
/// # Arguments
/// * `cache_control` - Optional `Cache-Control` response header value.
/// * `now` - Current Unix timestamp in seconds.
/// # Returns
/// A [`CachePolicy`] describing storage eligibility and expiry.
/// # Examples
/// ```rust,ignore
/// let policy = cache_policy(Some("max-age=60"), now);
/// ```
pub(super) fn cache_policy(cache_control: Option<&str>, now: u64) -> CachePolicy {
    let mut no_store = false;
    let mut no_cache = false;
    let mut max_age = None;
    if let Some(header) = cache_control {
        for raw in header.split(',') {
            let part = raw.trim();
            let (name, value) = match part.split_once('=') {
                Some((name, value)) => (name.trim(), Some(value.trim().trim_matches('"'))),
                None => (part, None),
            };
            if name.eq_ignore_ascii_case("no-store") {
                no_store = true;
            } else if name.eq_ignore_ascii_case("no-cache") {
                no_cache = true;
            } else if name.eq_ignore_ascii_case("max-age")
                && let Some(secs) = value.and_then(|value| value.parse::<u64>().ok())
            {
                max_age = Some(secs);
            }
        }
    }
    let ttl = if no_cache {
        0
    } else {
        max_age.unwrap_or(DEFAULT_TTL_SECS)
    };
    CachePolicy {
        no_store,
        expires_at: now.saturating_add(ttl),
    }
}

/// Reads one response header as trimmed UTF-8 text.
/// # Arguments
/// * `response` - HTTP response whose headers are inspected.
/// * `name` - Header name to read.
/// # Returns
/// The trimmed header value, or `None` when absent, empty or non-UTF-8.
/// # Examples
/// ```rust,ignore
/// let etag = header_value(&response, "etag");
/// ```
pub(super) fn header_value(
    response: &ureq::http::Response<ureq::Body>,
    name: &str,
) -> Option<String> {
    response
        .headers()
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}
