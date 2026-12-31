//! Fabric Meta API helpers shared by instance providers and the launch flow.

use serde::Deserialize;

use less_error::{Error, Result};

/// Official Fabric Meta API base URL.
pub const FABRIC_META_BASE_URL: &str = "https://meta.fabricmc.net";

/// One loader entry returned by `/v2/versions/loader/{mc}`.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct FabricLoaderEntry {
    /// Loader metadata.
    pub loader: FabricLoaderInfo,
}

/// Version and stability of a Fabric Loader build.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct FabricLoaderInfo {
    /// Loader version string (for example `0.16.9`).
    pub version: String,
    /// Whether Fabric marks this build as stable.
    #[serde(default)]
    pub stable: bool,
}

/// URL listing compatible loader builds for `mc_version`.
///
/// # Arguments
///
/// * `base_url` - Fabric Meta API base URL; trailing slashes are ignored.
/// * `mc_version` - Minecraft version to list compatible loaders for.
///
/// # Returns
///
/// The full URL string for the loader list endpoint.
///
/// # Examples
///
/// ```rust,ignore
/// let url = loader_list_url(FABRIC_META_BASE_URL, "1.21.1");
/// ```
pub fn loader_list_url(base_url: &str, mc_version: &str) -> String {
    format!(
        "{}/v2/versions/loader/{mc_version}",
        base_url.trim_end_matches('/')
    )
}

/// URL of the Fabric profile JSON for a Minecraft and loader version.
///
/// # Arguments
///
/// * `base_url` - Fabric Meta API base URL; trailing slashes are ignored.
/// * `mc_version` - Minecraft version of the profile.
/// * `loader_version` - Fabric Loader version of the profile.
///
/// # Returns
///
/// The full URL string for the Fabric profile JSON endpoint.
///
/// # Examples
///
/// ```rust,ignore
/// let url = profile_url(FABRIC_META_BASE_URL, "1.21.1", "0.16.9");
/// ```
pub fn profile_url(base_url: &str, mc_version: &str, loader_version: &str) -> String {
    format!(
        "{}/v2/versions/loader/{mc_version}/{loader_version}/profile/json",
        base_url.trim_end_matches('/')
    )
}

/// Selects `requested` when present, otherwise the first stable loader or the first entry.
///
/// # Arguments
///
/// * `entries` - Loader entries returned by the Fabric Meta API.
/// * `requested` - Optional desired loader version; when present it must exist in `entries`.
///
/// # Returns
///
/// A `Result` containing the selected loader version string, or an error when none are available, the requested version is missing/invalid, or entries are empty.
///
/// # Examples
///
/// ```rust,ignore
/// let version = select_loader(&entries, Some("0.16.9"))?;
/// ```
pub fn select_loader(entries: &[FabricLoaderEntry], requested: Option<&str>) -> Result<String> {
    if entries.is_empty() {
        return Err(Error::NotFound(format!(
            "Fabric Loader for Minecraft {}",
            requested.unwrap_or("version")
        )));
    }
    if let Some(requested) = requested.map(str::trim).filter(|value| !value.is_empty()) {
        validate_version_token(requested, "Fabric Loader version")?;
        if entries.iter().any(|entry| entry.loader.version == requested) {
            return Ok(requested.to_string());
        }
        return Err(Error::InvalidInput(format!(
            "Fabric Loader {requested} is not available for this Minecraft version"
        )));
    }
    if let Some(stable) = entries.iter().find(|entry| entry.loader.stable) {
        return Ok(stable.loader.version.clone());
    }
    Ok(entries[0].loader.version.clone())
}

/// Rejects version strings that are unsafe to splice into URLs or file paths.
///
/// # Arguments
///
/// * `value` - Version token to validate.
/// * `what` - Human-readable label describing the token for error messages.
///
/// # Returns
///
/// A `Result` with `Ok(())` when the token is safe, or [`Error::InvalidInput`] describing the invalid value.
///
/// # Examples
///
/// ```rust,ignore
/// validate_version_token("1.21.1", "Minecraft version")?;
/// ```
pub fn validate_version_token(value: &str, what: &str) -> Result<()> {
    if value.is_empty()
        || value.len() > 96
        || value == "."
        || value.contains("..")
        || !value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '+' | '-'))
    {
        return Err(Error::InvalidInput(format!("invalid {what}: {value}")));
    }
    Ok(())
}

#[cfg(test)]
#[path = "test_fabric.rs"]
mod tests;
