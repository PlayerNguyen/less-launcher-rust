//! Raw Modrinth version payloads and conversions.

use serde::Deserialize;

use crate::{ProjectVersion, ResourceFile};

#[derive(Deserialize)]
pub(crate) struct RawVersion {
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
pub(crate) struct RawFile {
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
pub(crate) struct RawHashes {
    #[serde(default)]
    pub sha1: Option<String>,
}

impl From<RawVersion> for ProjectVersion {
/// Converts a raw version payload into a project version.
/// # Arguments
/// * `raw` - Input value.
/// # Returns
/// A normalized `ProjectVersion`.
/// # Examples
/// ```rust,ignore
/// let _ = from(raw);
/// ```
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
/// Converts a raw file payload into a resource file.
/// # Arguments
/// * `raw` - Input value.
/// # Returns
/// A normalized `ResourceFile`.
/// # Examples
/// ```rust,ignore
/// let _ = from(raw);
/// ```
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
