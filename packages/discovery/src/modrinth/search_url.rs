//! Modrinth search URL construction.

use crate::ResourceQuery;

use super::encode::encode_component;

/// Builds the Modrinth search URL for a resource query.
/// # Arguments
/// * `base_url` - Base URL for the API endpoints.
/// * `query` - Resource search query.
/// # Returns
/// A complete URL including encoded query parameters.
/// # Examples
/// ```rust,ignore
/// let _ = modrinth_search_url(base_url, query);
/// ```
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
