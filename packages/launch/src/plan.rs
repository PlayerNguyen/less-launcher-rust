//! Launch planning: turns a resolved version and asset index into a complete download plan.
//!
//! The plan includes the client jar, all active libraries (including native jars), the asset
//! index, every asset object and the log configuration file. Total byte counts feed the progress
//! bar and include all of these files.

use std::path::Path;

use less_error::Result;
use less_http_client::HttpClient;
use less_minecraft::assets::asset_tasks_with_base;
use less_minecraft::{AssetIndex, DownloadTask, Platform, VersionManifest};
use less_paths::{AppPaths, safe_join};

use crate::model::LaunchEndpoints;

/// Tasks needed for a launch (excluding asset objects, which require fetching the index first).
pub fn base_tasks(resolved: &less_minecraft::ResolvedVersion) -> Vec<DownloadTask> {
    let mut tasks = resolved.download_tasks();
    tasks.sort_by(|a, b| a.path.cmp(&b.path));
    tasks
}

/// Download tasks for every object in `index` using `resources_base_url`, deduplicated by hash.
pub fn asset_object_tasks(index: &AssetIndex, resources_base_url: &str) -> Vec<DownloadTask> {
    asset_tasks_with_base(index, resources_base_url)
}

/// Expected total bytes of all tasks with known sizes.
pub fn known_total_bytes(tasks: &[DownloadTask]) -> u64 {
    tasks.iter().filter_map(|task| task.size).sum()
}

/// Fetches the version manifest, selected version JSON (verifying manifest SHA-1), merges
/// `inheritsFrom` parents, and resolves libraries/natives/arguments for `platform`.
pub fn resolve_selected_version(
    client: &HttpClient,
    manifest_url: &str,
    version_id: &str,
    platform: &Platform,
) -> Result<less_minecraft::ResolvedVersion> {
    let manifest: VersionManifest = client.get_json_verified(manifest_url, None, None)?;
    let entry = manifest
        .versions
        .iter()
        .find(|entry| entry.id == version_id)
        .ok_or_else(|| less_error::Error::NotFound(format!("minecraft version {version_id}")))?;
    let root = client.get_json_verified::<less_minecraft::VersionDetails>(
        &entry.url,
        entry.sha1.as_deref(),
        None,
    )?;
    let merged = less_minecraft::resolve::resolve_inheritance(root, |parent_id| {
        let parent = manifest
            .versions
            .iter()
            .find(|entry| entry.id == parent_id)
            .ok_or_else(|| {
                less_error::Error::NotFound(format!("minecraft version {parent_id}"))
            })?;
        client.get_json_verified::<less_minecraft::VersionDetails>(
            &parent.url,
            parent.sha1.as_deref(),
            None,
        )
    })?;
    less_minecraft::resolve_version(&merged, platform)
}

/// Reads and parses a downloaded asset index from disk.
pub fn load_asset_index(paths: &AppPaths, resolved: &less_minecraft::ResolvedVersion) -> Result<Option<AssetIndex>> {
    let Some(index) = &resolved.asset_index else {
        return Ok(None);
    };
    let target = safe_join(paths.root(), &format!("assets/indexes/{}.json", index.id))?;
    let text = std::fs::read_to_string(&target)?;
    Ok(Some(serde_json::from_str(&text)?))
}

/// Reads and parses a downloaded asset index file from an explicit path.
pub fn read_asset_index_file(path: &Path) -> Result<AssetIndex> {
    let text = std::fs::read_to_string(path)?;
    Ok(serde_json::from_str(&text)?)
}

/// Builds the full ordered task list once the asset index is available.
pub fn full_tasks(
    resolved: &less_minecraft::ResolvedVersion,
    index: Option<&AssetIndex>,
    endpoints: &LaunchEndpoints,
) -> Vec<DownloadTask> {
    let mut tasks = base_tasks(resolved);
    if let Some(index) = index {
        tasks.extend(asset_object_tasks(index, &endpoints.resources_base_url));
    }
    tasks
}

#[cfg(test)]
#[path = "test_plan.rs"]
mod tests;
