use serde::Deserialize;

use crate::model::{Release, ReleaseAsset};
use crate::version::Version;

#[derive(Deserialize)]
pub(super) struct RawRelease {
    #[serde(default)]
    pub tag_name: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub published_at: Option<String>,
    #[serde(default)]
    pub prerelease: bool,
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub assets: Vec<RawAsset>,
}

#[derive(Deserialize)]
pub(super) struct RawAsset {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub browser_download_url: String,
    #[serde(default)]
    pub size: u64,
}

/// Converts a raw GitHub release payload into a [`Release`] when its tag is semver.
///
/// # Arguments
///
/// * `raw` - Deserialized GitHub release JSON payload.
///
/// # Returns
///
/// `Some(Release)` with parsed version and non-empty assets, or `None` when the tag cannot be
/// parsed as a semantic version.
///
/// # Examples
///
/// ```rust,ignore
/// let release = parse_release(raw_release);
/// assert!(release.is_some());
/// ```
pub(super) fn parse_release(raw: RawRelease) -> Option<Release> {
    let version = Version::parse(&raw.tag_name).ok()?;
    let assets = raw
        .assets
        .into_iter()
        .filter(|asset| !asset.name.is_empty() && !asset.browser_download_url.is_empty())
        .map(|asset| ReleaseAsset {
            name: asset.name,
            download_url: asset.browser_download_url,
            size: asset.size,
        })
        .collect();
    Some(Release {
        tag: raw.tag_name,
        version,
        name: raw.name.unwrap_or_default(),
        body: raw.body.unwrap_or_default(),
        published_at: raw.published_at,
        prerelease: raw.prerelease,
        draft: raw.draft,
        assets,
    })
}
