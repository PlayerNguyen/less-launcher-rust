//! Shared loader-profile merging with the vanilla Minecraft parent chain.

use less_error::{Error, Result};
use less_http_client::HttpClient;
use less_minecraft::{
    Platform, ResolvedVersion, VersionDetails, VersionManifest,
    resolve::{resolve_inheritance, resolve_version},
};

/// Fetches one Minecraft version from the manifest and merges its inheritance chain.
///
/// # Arguments
///
/// * `client` - HTTP client used for verified JSON requests.
/// * `manifest_url` - URL of the Minecraft version manifest.
/// * `version_id` - Version identifier to fetch.
///
/// # Returns
///
/// The merged `VersionDetails` with parent inheritance resolved, or an error on lookup/request
/// failure.
///
/// # Examples
///
/// ```rust,ignore
/// let details = fetch_vanilla_chain(&client, &manifest_url, "1.20.1")?;
/// ```
pub fn fetch_vanilla_chain(
    client: &HttpClient,
    manifest_url: &str,
    version_id: &str,
) -> Result<VersionDetails> {
    let manifest: VersionManifest = client.get_json_verified(manifest_url, None, None)?;
    let entry = manifest
        .versions
        .iter()
        .find(|entry| entry.id == version_id)
        .ok_or_else(|| Error::NotFound(format!("minecraft version {version_id}")))?;
    let root: VersionDetails =
        client.get_json_verified(&entry.url, entry.sha1.as_deref(), None)?;
    resolve_inheritance(root, |parent_id| {
        let parent = manifest
            .versions
            .iter()
            .find(|entry| entry.id == parent_id)
            .ok_or_else(|| Error::NotFound(format!("minecraft version {parent_id}")))?;
        client.get_json_verified(&parent.url, parent.sha1.as_deref(), None)
    })
}

/// Merges a loader profile with its vanilla parent and resolves it for `platform`.
///
/// # Arguments
///
/// * `client` - HTTP client used to fetch missing vanilla parents.
/// * `manifest_url` - URL of the Minecraft version manifest.
/// * `profile` - Loader profile details to merge with its parent chain.
/// * `platform` - Target platform used for rule evaluation.
///
/// # Returns
///
/// The resolved version for `platform`, or an error if fetching parents or resolving fails.
///
/// # Examples
///
/// ```rust,ignore
/// let resolved = resolve_profile_with_parent(&client, &manifest_url, profile, &platform)?;
/// ```
pub fn resolve_profile_with_parent(
    client: &HttpClient,
    manifest_url: &str,
    profile: VersionDetails,
    platform: &Platform,
) -> Result<ResolvedVersion> {
    let merged = resolve_inheritance(profile, |parent_id| {
        fetch_vanilla_chain(client, manifest_url, parent_id)
    })?;
    resolve_version(&merged, platform)
}
