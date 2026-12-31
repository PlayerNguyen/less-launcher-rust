//! Modrinth v2 API client for resource search and version downloads.

use less_error::Result;
use less_http_client::HttpClient;

use crate::{ResourcePage, ResourceQuery};

mod encode;
mod raw;
mod search_url;
mod versions;

use raw::{RawSearchResponse, parse_hit};
pub use search_url::modrinth_search_url;

/// Base URL of Modrinth's public v2 API.
pub const MODRINTH_API_BASE: &str = "https://api.modrinth.com/v2";
/// Descriptive User-Agent required by Modrinth's API.
pub const USER_AGENT: &str =
    "less-launcher/0.0.1 (https://github.com/PlayerNguyen/less-launcher-rust)";

/// Blocking client for the Modrinth API. Run calls from a worker thread.
#[derive(Clone)]
pub struct ModrinthClient {
    client: HttpClient,
    base_url: String,
}

impl ModrinthClient {
/// Creates a Modrinth client pointing at the public v2 API.
/// # Arguments
/// No arguments.
/// # Returns
/// A configured `ModrinthClient`.
/// # Examples
/// ```rust,ignore
/// let _ = new();
/// ```
    pub fn new() -> Self {
        Self::with_base_url(MODRINTH_API_BASE)
    }

/// Creates a Modrinth client with a custom API base URL.
/// # Arguments
/// * `base_url` - Base URL for the API endpoints.
/// # Returns
/// A configured `ModrinthClient`.
/// # Examples
/// ```rust,ignore
/// let _ = with_base_url(base_url);
/// ```
    pub fn with_base_url(base_url: impl Into<String>) -> Self {
        Self::with_client(HttpClient::new(), base_url)
    }

/// Creates a Modrinth client from an existing HTTP client and base URL.
/// # Arguments
/// * `client` - Shared HTTP client.
/// * `base_url` - Base URL for the API endpoints.
/// # Returns
/// A configured `ModrinthClient`.
/// # Examples
/// ```rust,ignore
/// let _ = with_client(client, base_url);
/// ```
    pub fn with_client(client: HttpClient, base_url: impl Into<String>) -> Self {
        ModrinthClient {
            client,
            base_url: base_url.into().trim_end_matches('/').to_string(),
        }
    }

/// Searches Modrinth projects matching a resource query.
/// # Arguments
/// * `query` - Resource search query.
/// # Returns
/// A parsed page of resource projects or an API error.
/// # Examples
/// ```rust,ignore
/// let _ = value.search(/* value */);
/// ```
    pub fn search(&self, query: &ResourceQuery) -> Result<ResourcePage> {
        let url = modrinth_search_url(&self.base_url, query);
        let body = self.client.get_text_with_headers(
            &url,
            &[("User-Agent", USER_AGENT), ("Accept", "application/json")],
        )?;
        let raw: RawSearchResponse = serde_json::from_str(&body)?;
        let projects = raw
            .hits
            .into_iter()
            .map(|hit| parse_hit(hit, query.resource_type))
            .collect();
        Ok(ResourcePage {
            projects,
            page: query.page.max(1),
            page_size: query.page_size.max(1),
            total_hits: raw.total_hits,
        })
    }

/// Returns the shared HTTP client used by this Modrinth client.
/// # Arguments
/// No arguments.
/// # Returns
/// A reference to the underlying `HttpClient`.
/// # Examples
/// ```rust,ignore
/// let _ = value.client();
/// ```
    pub(super) fn client(&self) -> &HttpClient {
        &self.client
    }

/// Returns the configured Modrinth API base URL.
/// # Arguments
/// No arguments.
/// # Returns
/// The trimmed base URL string.
/// # Examples
/// ```rust,ignore
/// let _ = value.base_url();
/// ```
    pub(super) fn base_url(&self) -> &str {
        &self.base_url
    }
}

impl Default for ModrinthClient {
/// Creates a default Modrinth client.
/// # Arguments
/// No arguments.
/// # Returns
/// A client configured for the public API.
/// # Examples
/// ```rust,ignore
/// let _ = default();
/// ```
    fn default() -> Self {
        Self::new()
    }
}
