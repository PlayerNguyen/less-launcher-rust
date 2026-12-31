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
///
/// # Arguments
///
/// * `resolved` - Resolved Minecraft version whose download tasks are collected.
///
/// # Returns
///
/// Download tasks sorted deterministically by destination path.
///
/// # Examples
///
/// ```rust,ignore
/// let tasks = base_tasks(&resolved);
/// ```
pub fn base_tasks(resolved: &less_minecraft::ResolvedVersion) -> Vec<DownloadTask> {
    let mut tasks = resolved.download_tasks();
    tasks.sort_by(|a, b| a.path.cmp(&b.path));
    tasks
}

/// Download tasks for every object in `index` using `resources_base_url`, deduplicated by hash.
///
/// # Arguments
///
/// * `index` - Parsed asset index listing objects and virtual mappings.
/// * `resources_base_url` - Base URL for downloading asset objects.
///
/// # Returns
///
/// Deduplicated download tasks for all asset objects in the index.
///
/// # Examples
///
/// ```rust,ignore
/// let tasks = asset_object_tasks(&index, &endpoints.resources_base_url);
/// ```
pub fn asset_object_tasks(index: &AssetIndex, resources_base_url: &str) -> Vec<DownloadTask> {
    asset_tasks_with_base(index, resources_base_url)
}

/// Expected total bytes of all tasks with known sizes.
///
/// # Arguments
///
/// * `tasks` - Download tasks to sum.
///
/// # Returns
///
/// Sum of known `size` values; tasks with unknown sizes are skipped.
///
/// # Examples
///
/// ```rust,ignore
/// let total = known_total_bytes(&tasks);
/// ```
pub fn known_total_bytes(tasks: &[DownloadTask]) -> u64 {
    tasks.iter().filter_map(|task| task.size).sum()
}

/// Fetches the version manifest, selected version JSON (verifying manifest SHA-1), merges
/// `inheritsFrom` parents, and resolves libraries/natives/arguments for `platform`.
///
/// # Arguments
///
/// * `client` - HTTP client used for verified JSON requests.
/// * `manifest_url` - URL of the Minecraft version manifest.
/// * `version_id` - Version identifier to select from the manifest.
/// * `platform` - Target platform used for rule evaluation.
///
/// # Returns
///
/// The resolved version for `platform`, or an error if the version is missing or a request fails.
///
/// # Examples
///
/// ```rust,ignore
/// let resolved = resolve_selected_version(&client, &manifest_url, "1.20.1", &platform)?;
/// ```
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
///
/// # Arguments
///
/// * `paths` - Application paths used to locate the assets directory.
/// * `resolved` - Resolved version describing which asset index to load.
///
/// # Returns
///
/// `Some(index)` when the version references an asset index, `None` when it has none; errors if
/// the file cannot be read or parsed.
///
/// # Examples
///
/// ```rust,ignore
/// let index = load_asset_index(&paths, &resolved)?;
/// ```
pub fn load_asset_index(paths: &AppPaths, resolved: &less_minecraft::ResolvedVersion) -> Result<Option<AssetIndex>> {
    let Some(index) = &resolved.asset_index else {
        return Ok(None);
    };
    let target = safe_join(paths.root(), &format!("assets/indexes/{}.json", index.id))?;
    let text = std::fs::read_to_string(&target)?;
    Ok(Some(serde_json::from_str(&text)?))
}

/// Reads and parses a downloaded asset index file from an explicit path.
///
/// # Arguments
///
/// * `path` - Path to an asset index JSON file.
///
/// # Returns
///
/// The parsed `AssetIndex`, or an error if reading or parsing fails.
///
/// # Examples
///
/// ```rust,ignore
/// let index = read_asset_index_file(Path::new("/tmp/17.json"))?;
/// ```
pub fn read_asset_index_file(path: &Path) -> Result<AssetIndex> {
    let text = std::fs::read_to_string(path)?;
    Ok(serde_json::from_str(&text)?)
}

/// Builds the full ordered task list once the asset index is available.
///
/// # Arguments
///
/// * `resolved` - Resolved version supplying base download tasks.
/// * `index` - Optional asset index supplying asset object tasks.
/// * `endpoints` - Launch endpoints providing the resources base URL.
///
/// # Returns
///
/// The combined task list: base tasks first, then asset object tasks when an index is present.
///
/// # Examples
///
/// ```rust,ignore
/// let tasks = full_tasks(&resolved, index.as_ref(), &endpoints);
/// ```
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
