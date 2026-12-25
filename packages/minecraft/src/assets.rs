//! Asset index utilities: hashed object URLs and download task planning.

use std::collections::HashSet;

use crate::endpoints::RESOURCES_BASE_URL;
use crate::types::{AssetIndex, AssetIndexRef, DownloadTask};

/// URL of a hashed asset object in Mojang's resource CDN.
pub fn asset_object_url(hash: &str) -> String {
    let prefix = hash.get(..2).unwrap_or("00");
    format!("{RESOURCES_BASE_URL}/{prefix}/{hash}")
}

/// Download tasks for every object in an asset index, with deduplicated hashes and stable order.
///
/// Paths are relative to the Minecraft root (`assets/objects/<first2>/<hash>`).
pub fn asset_tasks(index: &AssetIndex) -> Vec<DownloadTask> {
    asset_tasks_with_base(index, RESOURCES_BASE_URL)
}

/// Same as [`asset_tasks`] but downloads objects from `resources_base_url`.
///
/// `resources_base_url` is the CDN root (for example an official or mirror URL); trailing
/// slashes are ignored.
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
