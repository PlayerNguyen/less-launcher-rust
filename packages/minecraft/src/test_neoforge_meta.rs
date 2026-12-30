use super::*;

#[test]
fn maps_minecraft_versions_to_neoforge_prefixes() {
    assert_eq!(loader_prefix("1.21.4").as_deref(), Some("21.4."));
    assert_eq!(loader_prefix("1.21").as_deref(), Some("21.0."));
    assert_eq!(loader_prefix("1.20.4").as_deref(), Some("20.4."));
    assert_eq!(loader_prefix("26.4.1").as_deref(), Some("26.4.1."));
    assert_eq!(loader_prefix("1.20.1"), None);
}

#[test]
fn parses_stable_neoforge_versions_newest_first() {
    let xml = "<metadata><versions>\
        <version>21.4.0-beta</version>\
        <version>21.4.99</version>\
        <version>21.4.161</version>\
        <version>21.1.269</version>\
        </versions></metadata>";
    let versions = parse_loader_versions(xml, "1.21.4").unwrap();
    assert_eq!(versions, vec!["21.4.161", "21.4.99"]);
}

#[test]
fn parses_legacy_neoforge_versions_and_builds_release() {
    let xml = "<metadata><versions>\
        <version>1.20.1-47.1.106</version>\
        <version>1.20.1-47.1.9</version>\
        </versions></metadata>";
    let versions = parse_loader_versions(xml, "1.20.1").unwrap();
    assert_eq!(versions, vec!["47.1.106", "47.1.9"]);
    let legacy = release("https://maven.neoforged.net/releases", "1.20.1", "47.1.106")
        .unwrap();
    assert_eq!(legacy.version_id, "1.20.1-forge-47.1.106");
    assert!(legacy.legacy);
    assert_eq!(
        legacy.installer_url,
        "https://maven.neoforged.net/releases/net/neoforged/forge/1.20.1-47.1.106/forge-1.20.1-47.1.106-installer.jar"
    );

    let modern = release("https://maven.neoforged.net/releases", "1.21.4", "21.4.161")
        .unwrap();
    assert_eq!(modern.version_id, "neoforge-21.4.161");
    assert_eq!(
        modern.installer_url,
        "https://maven.neoforged.net/releases/net/neoforged/neoforge/21.4.161/neoforge-21.4.161-installer.jar"
    );
}

#[test]
fn selects_requested_or_newest_neoforge_loader() {
    let versions = vec!["21.4.161".to_string(), "21.4.99".to_string()];
    assert_eq!(select_loader(&versions, "1.21.4", None).unwrap(), "21.4.161");
    assert_eq!(
        select_loader(&versions, "1.21.4", Some("21.4.99")).unwrap(),
        "21.4.99"
    );
    assert!(select_loader(&versions, "1.21.4", Some("../bad")).is_err());
}
