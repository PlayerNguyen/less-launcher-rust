//! Modrinth v2 API client for resource search and version downloads.

use less_error::Result;
use less_http_client::HttpClient;

use crate::{ResourcePage, ResourceQuery};

mod encode;
mod raw;
mod versions;

use encode::encode_component;
use raw::{RawSearchResponse, parse_hit};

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
    /// Creates a client pointing at Modrinth's public API.
    pub fn new() -> Self {
        Self::with_base_url(MODRINTH_API_BASE)
    }

    /// Creates a client with a custom API base URL (tests and mirrors).
    pub fn with_base_url(base_url: impl Into<String>) -> Self {
        Self::with_client(HttpClient::new(), base_url)
    }

    /// Creates a client using an existing HTTP client and base URL.
    pub fn with_client(client: HttpClient, base_url: impl Into<String>) -> Self {
        ModrinthClient {
            client,
            base_url: base_url.into().trim_end_matches('/').to_string(),
        }
    }

    /// Searches Modrinth projects for `query`.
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

    pub(super) fn client(&self) -> &HttpClient {
        &self.client
    }

    pub(super) fn base_url(&self) -> &str {
        &self.base_url
    }
}

impl Default for ModrinthClient {
    fn default() -> Self {
        Self::new()
    }
}

/// Builds the full Modrinth `/search` URL for `query`.
pub fn modrinth_search_url(base_url: &str, query: &ResourceQuery) -> String {
    let base = base_url.trim_end_matches('/');
    let text = encode_component(query.query.trim());
    let facets = encode_component(&query.facets_json());
    format!(
        "{base}/search?query={text}&facets={facets}&index={}&offset={}&limit={}",
        query.sort.modrinth_index(),
        query.offset(),
        query.page_size.max(1)
    )
}
