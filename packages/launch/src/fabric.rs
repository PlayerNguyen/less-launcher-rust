//! Resolves a Fabric loader profile and merges it with its vanilla Minecraft parent.

use less_error::{Error, Result};
use less_http_client::HttpClient;
use less_minecraft::fabric::{
    FabricLoaderEntry, loader_list_url, profile_url, select_loader, validate_version_token,
};
use less_minecraft::{
    Platform, ResolvedVersion, VersionDetails, VersionManifest,
    resolve::{resolve_inheritance, resolve_version},
};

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
    let merged = resolve_inheritance(profile, |parent_id| {
        fetch_vanilla_chain(client, manifest_url, parent_id)
    })?;
    resolve_version(&merged, platform)
}

fn fetch_vanilla_chain(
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

#[cfg(test)]
#[path = "test_fabric.rs"]
mod tests;
