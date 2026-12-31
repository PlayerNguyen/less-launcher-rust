//! Resource project metadata and loader compatibility helpers.

use crate::ResourceType;

mod loaders;
pub use loaders::{KNOWN_LOADERS, loader_from_id, loader_id, loader_label};

/// One resource project from a provider search response.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceProject {
    /// Stable provider project id.
    pub id: String,
    /// URL slug used for display keys.
    pub slug: String,
    /// Project title.
    pub title: String,
    /// Primary author or organization.
    pub author: String,
    /// Short description.
    pub description: String,
    /// Optional icon URL from the provider.
    pub icon_url: Option<String>,
    /// Optional cover/gallery image URL from the provider.
    pub cover_url: Option<String>,
    /// Gallery image URLs returned by the provider, featured image first.
    pub gallery_urls: Vec<String>,
    /// Total downloads.
    pub downloads: u64,
    /// Total followers.
    pub follows: u64,
    /// Provider category and loader ids.
    pub categories: Vec<String>,
    /// Supported Minecraft versions.
    pub versions: Vec<String>,
    /// Resource type the project was found under.
    pub resource_type: ResourceType,
    /// ISO publish timestamp.
    pub date_created: String,
    /// ISO last-update timestamp.
    pub date_modified: String,
    /// Latest provider version id, when available.
    pub latest_version: Option<String>,
    /// License label, when available.
    pub license: Option<String>,
}

impl ResourceProject {
/// Checks whether a project lists a Minecraft version as supported.
/// # Arguments
/// * `version` - Input value.
/// # Returns
/// `true` when versions are empty or contain the requested version.
/// # Examples
/// ```rust,ignore
/// let _ = value.supports_version(/* value */);
/// ```
    pub fn supports_version(&self, version: &str) -> bool {
        self.versions.is_empty()
            || self
                .versions
                .iter()
                .any(|supported| supported == version.trim())
    }

/// Returns the short date shown in card footers.
/// # Arguments
/// No arguments.
/// # Returns
/// A ten-character date prefix or the raw timestamp when shorter.
/// # Examples
/// ```rust,ignore
/// let _ = value.updated_date();
/// ```
    pub fn updated_date(&self) -> &str {
        let raw = if self.date_modified.is_empty() {
            &self.date_created
        } else {
            &self.date_modified
        };
        raw.get(..10).unwrap_or(raw)
    }
}

/// Formats large download or follower counts compactly.
/// # Arguments
/// * `count` - Numeric count to format.
/// # Returns
/// A compact string such as `14.2M` or `1.5K`.
/// # Examples
/// ```rust,ignore
/// let _ = format_count(count);
/// ```
pub fn format_count(count: u64) -> String {
    let compact = |value: f64, suffix: &str| {
        let text = format!("{value:.1}");
        let text = text.trim_end_matches(".0");
        format!("{text}{suffix}")
    };
    if count >= 1_000_000 {
        compact(count as f64 / 1_000_000.0, "M")
    } else if count >= 1_000 {
        compact(count as f64 / 1_000.0, "K")
    } else {
        count.to_string()
    }
}
