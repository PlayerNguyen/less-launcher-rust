//! Raw Modrinth API response shapes and conversions to domain models.

use serde::Deserialize;

use crate::{ResourceProject, ResourceType};

#[derive(Deserialize)]
pub(super) struct RawSearchResponse {
    #[serde(default)]
    pub hits: Vec<RawHit>,
    #[serde(default)]
    pub total_hits: u32,
}

#[derive(Deserialize)]
pub(super) struct RawHit {
    pub project_id: String,
    #[serde(default)]
    pub slug: String,
    pub title: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub versions: Vec<String>,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default)]
    pub follows: u64,
    #[serde(default)]
    pub icon_url: Option<String>,
    #[serde(default)]
    pub gallery: Vec<String>,
    #[serde(default)]
    pub featured_gallery: Option<String>,
    #[serde(default)]
    pub date_created: String,
    #[serde(default)]
    pub date_modified: String,
    #[serde(default)]
    pub latest_version: Option<String>,
    #[serde(default)]
    pub license: Option<String>,
}

/// Converts a raw Modrinth search hit into a resource project.
/// # Arguments
/// * `hit` - Input value.
/// * `resource_type` - Selected resource type.
/// # Returns
/// A normalized `ResourceProject` with cover selection applied.
/// # Examples
/// ```rust,ignore
/// let _ = parse_hit(hit, resource_type);
/// ```
pub(super) fn parse_hit(hit: RawHit, resource_type: ResourceType) -> ResourceProject {
    let mut gallery_urls = Vec::new();
    for url in hit.featured_gallery.into_iter().chain(hit.gallery) {
        let url = url.trim().to_string();
        if !url.is_empty() && !gallery_urls.contains(&url) {
            gallery_urls.push(url);
        }
    }
    let cover_url = gallery_urls.first().cloned();
    ResourceProject {
        id: hit.project_id,
        slug: hit.slug,
        title: hit.title,
        author: hit.author,
        description: hit.description,
        icon_url: hit.icon_url,
        cover_url,
        gallery_urls,
        downloads: hit.downloads,
        follows: hit.follows,
        categories: hit.categories,
        versions: hit.versions,
        resource_type,
        date_created: hit.date_created,
        date_modified: hit.date_modified,
        latest_version: hit.latest_version,
        license: hit.license,
    }
}

mod version;
pub(super) use version::RawVersion;
