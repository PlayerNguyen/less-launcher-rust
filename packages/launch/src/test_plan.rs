use super::*;
use less_minecraft::AssetObject;
use std::collections::HashMap;

#[test]
fn asset_tasks_use_configured_cdn_and_deduplicate() {
    let hash = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4";
    let index = AssetIndex {
        objects: HashMap::from([
            (
                "a".to_string(),
                AssetObject {
                    hash: hash.into(),
                    size: 12,
                },
            ),
            (
                "b".to_string(),
                AssetObject {
                    hash: hash.into(),
                    size: 12,
                },
            ),
        ]),
    };
    let tasks = asset_object_tasks(&index, "http://127.0.0.1:9/cdn/");
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].path, format!("assets/objects/e3/{hash}"));
    assert_eq!(tasks[0].url, format!("http://127.0.0.1:9/cdn/e3/{hash}"));
    assert_eq!(tasks[0].size, Some(12));
    assert_eq!(known_total_bytes(&tasks), 12);
}
