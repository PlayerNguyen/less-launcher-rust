//! Raw Modrinth API response shapes and conversions to domain models.

use serde::Deserialize;

use crate::{ProjectVersion, ResourceFile, ResourceProject, ResourceType};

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

pub(super) fn parse_hit(hit: RawHit, resource_type: ResourceType) -> ResourceProject {
    let cover_url = hit
        .featured_gallery
        .filter(|url| !url.trim().is_empty())
        .or_else(|| {
            hit.gallery
                .into_iter()
                .find(|url| !url.trim().is_empty())
        });
    ResourceProject {
        id: hit.project_id,
        slug: hit.slug,
        title: hit.title,
        author: hit.author,
        description: hit.description,
        icon_url: hit.icon_url,
        cover_url,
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

#[derive(Deserialize)]
pub(super) struct RawVersion {
    pub id: String,
    #[serde(default)]
    pub name: String,
    pub version_number: String,
    #[serde(default)]
    pub game_versions: Vec<String>,
    #[serde(default)]
    pub loaders: Vec<String>,
    #[serde(default)]
    pub date_published: String,
    #[serde(default)]
    pub files: Vec<RawFile>,
}

#[derive(Deserialize)]
pub(super) struct RawFile {
    pub filename: String,
    pub url: String,
    #[serde(default)]
    pub primary: bool,
    #[serde(default)]
    pub size: u64,
    #[serde(default)]
    pub hashes: RawHashes,
}

#[derive(Deserialize, Default)]
pub(super) struct RawHashes {
    #[serde(default)]
    pub sha1: Option<String>,
}

impl From<RawVersion> for ProjectVersion {
    fn from(raw: RawVersion) -> Self {
        ProjectVersion {
            id: raw.id,
            name: raw.name,
            version_number: raw.version_number,
            game_versions: raw.game_versions,
            loaders: raw.loaders,
            date_published: raw.date_published,
            files: raw.files.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<RawFile> for ResourceFile {
    fn from(raw: RawFile) -> Self {
        ResourceFile {
            filename: raw.filename,
            url: raw.url,
            primary: raw.primary,
            size: raw.size,
            sha1: raw.hashes.sha1,
        }
    }
}
