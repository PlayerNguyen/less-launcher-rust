//! Asset index utilities: hashed object URLs and download task planning.

use std::collections::HashSet;

use crate::endpoints::RESOURCES_BASE_URL;
use crate::types::{AssetIndex, AssetIndexRef, DownloadTask};

/// URL of a hashed asset object in Mojang's resource CDN.
///
/// # Arguments
///
/// * `hash` - Hex SHA-1 hash of the asset object; its first two characters form the CDN bucket path.
///
/// # Returns
///
/// The full HTTP URL to the hashed object on Mojang's resource CDN.
///
/// # Examples
///
/// ```rust,ignore
/// let url = asset_object_url("e3b0c44298fc1c149afbf4c8996fb92427ae41e4");
/// ```
pub fn asset_object_url(hash: &str) -> String {
    let prefix = hash.get(..2).unwrap_or("00");
    format!("{RESOURCES_BASE_URL}/{prefix}/{hash}")
}

/// Download tasks for every object in an asset index, with deduplicated hashes and stable order.
///
/// Paths are relative to the Minecraft root (`assets/objects/<first2>/<hash>`).
///
/// # Arguments
///
/// * `index` - Parsed asset index whose objects should be turned into download tasks.
///
/// # Returns
///
/// A sorted list of [`DownloadTask`] entries pointing at Mojang's resource CDN, one per unique object hash.
///
/// # Examples
///
/// ```rust,ignore
/// let tasks = asset_tasks(&index);
/// ```
pub fn asset_tasks(index: &AssetIndex) -> Vec<DownloadTask> {
    asset_tasks_with_base(index, RESOURCES_BASE_URL)
}

/// Same as [`asset_tasks`] but downloads objects from `resources_base_url`.
///
/// `resources_base_url` is the CDN root (for example an official or mirror URL); trailing
/// slashes are ignored.
///
/// # Arguments
///
/// * `index` - Parsed asset index whose objects should be turned into download tasks.
/// * `resources_base_url` - CDN root URL used to build object URLs; trailing slashes are trimmed.
///
/// # Returns
///
/// A sorted list of [`DownloadTask`] entries with deduplicated hashes pointing at the given base URL.
///
/// # Examples
///
/// ```rust,ignore
/// let tasks = asset_tasks_with_base(&index, "https://mirror.example/resources");
/// ```
pub fn asset_tasks_with_base(index: &AssetIndex, resources_base_url: &str) -> Vec<DownloadTask> {
    let base = resources_base_url.trim_end_matches('/');
    let mut seen = HashSet::new();
    let mut tasks = Vec::new();
    for object in index.objects.values() {
        if !seen.insert(object.hash.clone()) {
            continue;
        }
        let prefix = object.hash.get(..2).unwrap_or("00");
        tasks.push(DownloadTask {
            path: format!("assets/objects/{prefix}/{}", object.hash),
            url: format!("{base}/{prefix}/{}", object.hash),
            sha1: Some(object.hash.clone()),
            size: Some(object.size),
        });
    }
    tasks.sort_by(|a, b| a.path.cmp(&b.path));
    tasks
}

/// Download task for the asset index JSON itself (`assets/indexes/{id}.json`).
///
/// # Arguments
///
/// * `index` - Asset index reference containing the id, URL, hash and size of the index JSON.
///
/// # Returns
///
/// A [`DownloadTask`] describing where to store and fetch the asset index JSON.
///
/// # Examples
///
/// ```rust,ignore
/// let task = asset_index_task(&details.asset_index);
/// ```
pub fn asset_index_task(index: &AssetIndexRef) -> DownloadTask {
    DownloadTask {
        path: format!("assets/indexes/{}.json", index.id),
        url: index.url.clone(),
        sha1: index.sha1.clone(),
        size: index.size,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::AssetObject;
    use std::collections::HashMap;

    #[test]
    fn builds_asset_urls_and_deduplicates_objects() {
        let hash = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4";
        assert_eq!(
            asset_object_url(hash),
            format!("https://resources.download.minecraft.net/e3/{hash}")
        );
        let index = AssetIndex {
            objects: HashMap::from([
                ("a".to_string(), AssetObject { hash: hash.into(), size: 10 }),
                ("b".to_string(), AssetObject { hash: hash.into(), size: 10 }),
            ]),
        };
        let tasks = asset_tasks(&index);
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].path, format!("assets/objects/e3/{hash}"));
    }
}
