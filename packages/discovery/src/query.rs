//! Discovery search query and Modrinth facet generation.

use less_core::Loader;
use serde_json::json;

use crate::{ResourceSort, ResourceType};

/// Default number of resources shown per page.
pub const DEFAULT_PAGE_SIZE: u32 = 12;

/// Parameters for one resource search request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceQuery {
    /// Search text matched against resource names and metadata.
    pub query: String,
    /// Resource type filter.
    pub resource_type: ResourceType,
    /// Sort order.
    pub sort: ResourceSort,
    /// Current instance loader, used for compatibility display and installs.
    pub loader: Option<Loader>,
    /// Current instance Minecraft version.
    pub game_version: Option<String>,
    /// 1-based page number.
    pub page: u32,
    /// Items per page.
    pub page_size: u32,
}

impl ResourceQuery {
/// Creates a one-page query for a resource type.
/// # Arguments
/// * `resource_type` - Selected resource type.
/// # Returns
/// A query using default sort, page size and empty text.
/// # Examples
/// ```rust,ignore
/// let _ = new(resource_type);
/// ```
    pub fn new(resource_type: ResourceType) -> Self {
        ResourceQuery {
            query: String::new(),
            resource_type,
            sort: ResourceSort::Relevance,
            loader: None,
            game_version: None,
            page: 1,
            page_size: DEFAULT_PAGE_SIZE,
        }
    }

/// Computes the number of results to skip before this page.
/// # Arguments
/// No arguments.
/// # Returns
/// The zero-based result offset.
/// # Examples
/// ```rust,ignore
/// let _ = value.offset();
/// ```
    pub fn offset(&self) -> u32 {
        self.page
            .saturating_sub(1)
            .saturating_mul(self.page_size.max(1))
    }

/// Builds the Modrinth facets JSON for resource type and version filters.
/// # Arguments
/// No arguments.
/// # Returns
/// A JSON array string suitable for the API facets parameter.
/// # Examples
/// ```rust,ignore
/// let _ = value.facets_json();
/// ```
    pub fn facets_json(&self) -> String {
        let mut facets = vec![vec![format!("project_type:{}", self.resource_type.code())]];
        if let Some(version) = self
            .game_version
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            facets.push(vec![format!("versions:{version}")]);
        }
        let value = json!(facets);
        value.to_string()
    }
}
