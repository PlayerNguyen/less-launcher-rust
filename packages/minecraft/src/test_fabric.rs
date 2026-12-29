use super::*;

fn entries() -> Vec<FabricLoaderEntry> {
    vec![
        FabricLoaderEntry {
            loader: FabricLoaderInfo {
                version: "0.20.0".into(),
                stable: false,
            },
        },
        FabricLoaderEntry {
            loader: FabricLoaderInfo {
                version: "0.20.1".into(),
                stable: true,
            },
        },
    ]
}

#[test]
fn builds_fabric_meta_urls() {
    assert_eq!(
        loader_list_url("https://meta.fabricmc.net/", "1.21.4"),
        "https://meta.fabricmc.net/v2/versions/loader/1.21.4"
    );
    assert_eq!(
        profile_url("https://meta.fabricmc.net", "1.21.4", "0.20.1"),
        "https://meta.fabricmc.net/v2/versions/loader/1.21.4/0.20.1/profile/json"
    );
}

#[test]
fn selects_stable_or_explicit_loader() {
    assert_eq!(select_loader(&entries(), None).unwrap(), "0.20.1");
    assert_eq!(
        select_loader(&entries(), Some("0.20.0")).unwrap(),
        "0.20.0"
    );
    assert!(select_loader(&entries(), Some("9.9.9")).is_err());
    assert!(select_loader(&[], None).is_err());
}

#[test]
fn rejects_unsafe_version_tokens() {
    assert!(validate_version_token("1.21.4-pre1", "version").is_ok());
    assert!(validate_version_token("../evil", "version").is_err());
    assert!(validate_version_token("a/b", "version").is_err());
    assert!(validate_version_token("", "version").is_err());
}
