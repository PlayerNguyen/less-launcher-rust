//! Resolves a Fabric loader profile and merges it with its vanilla Minecraft parent.

use less_error::{Error, Result};
use less_http_client::HttpClient;
use less_minecraft::fabric::{
    FabricLoaderEntry, loader_list_url, profile_url, select_loader, validate_version_token,
};
use less_minecraft::{Platform, ResolvedVersion, VersionDetails};

/// Fetches the Fabric profile, merges the vanilla parent chain and resolves launch metadata.
pub fn resolve_fabric_version(
    client: &HttpClient,
    manifest_url: &str,
    fabric_base_url: &str,
    minecraft_version: &str,
    requested_loader: Option<&str>,
    platform: &Platform,
) -> Result<ResolvedVersion> {
    validate_version_token(minecraft_version, "Minecraft version")?;
    let loader = match requested_loader.map(str::trim).filter(|value| !value.is_empty()) {
        Some(version) => {
            validate_version_token(version, "Fabric Loader version")?;
            version.to_string()
        }
        None => {
            let url = loader_list_url(fabric_base_url, minecraft_version);
            let entries: Vec<FabricLoaderEntry> =
                client.get_json_verified(&url, None, None)?;
            select_loader(&entries, None)?
        }
    };
    let url = profile_url(fabric_base_url, minecraft_version, &loader);
    let profile: VersionDetails = client.get_json_verified(&url, None, None)?;
    if let Some(parent) = &profile.inherits_from
        && parent != minecraft_version
    {
        return Err(Error::InvalidInput(format!(
            "Fabric profile inherits from {parent}, expected {minecraft_version}"
        )));
    }
    crate::profile::resolve_profile_with_parent(client, manifest_url, profile, platform)
}

#[cfg(test)]
#[path = "test_fabric.rs"]
mod tests;
