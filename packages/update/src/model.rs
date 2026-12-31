//! Public release and asset data types.

use crate::version::Version;

/// One downloadable file attached to a GitHub Release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseAsset {
    /// File name inside the release, for example `less-launcher-v0.2.0-windows-x64.zip`.
    pub name: String,
    /// URL used to download the asset.
    pub download_url: String,
    /// Expected size in bytes reported by GitHub, or `0` when unknown.
    pub size: u64,
}

/// A GitHub Release parsed into update-relevant fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    /// Release tag, for example `v0.2.0`.
    pub tag: String,
    /// Parsed semantic version of [`Release::tag`].
    pub version: Version,
    /// Release display name (may be empty).
    pub name: String,
    /// Release body markdown (may be empty).
    pub body: String,
    /// ISO-8601 publication timestamp when the release was published.
    pub published_at: Option<String>,
    /// Whether GitHub marks the release as a prerelease.
    pub prerelease: bool,
    /// Whether the release is still a draft.
    pub draft: bool,
    /// Assets attached to the release.
    pub assets: Vec<ReleaseAsset>,
}

impl Release {
    /// Returns the asset with the exact `name`, if present.
    ///
    /// # Arguments
    ///
    /// * `name` - Exact asset file name to look up.
    ///
    /// # Returns
    ///
    /// A reference to the matching [`ReleaseAsset`], or `None` when no asset matches.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let checksum_asset = release.asset("SHA256SUMS.txt");
    /// ```
    pub fn asset(&self, name: &str) -> Option<&ReleaseAsset> {
        self.assets.iter().find(|asset| asset.name == name)
    }

    /// Returns `true` for published, non-prerelease releases.
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// `true` when the release is neither a draft nor a prerelease.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// if release.is_stable() {
    ///     println!("stable {}", release.tag);
    /// }
    /// ```
    pub fn is_stable(&self) -> bool {
        !self.draft && !self.prerelease
    }
}
