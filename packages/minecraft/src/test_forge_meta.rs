use super::*;

#[test]
fn parses_forge_versions_for_a_minecraft_version_newest_first() {
    let xml = "<metadata><versions>\
        <version>1.20.1-47.4.32</version>\
        <version>1.21.4-54.1.6</version>\
        <version>1.21.4-54.1.22</version>\
        <version>1.20.1-47.4.29</version>\
        </versions></metadata>";
    let versions = parse_loader_versions(xml, "1.21.4").unwrap();
    assert_eq!(versions, vec!["54.1.22", "54.1.6"]);
}

#[test]
fn selects_requested_or_newest_forge_loader() {
    let versions = vec!["54.1.22".to_string(), "54.1.6".to_string()];
    assert_eq!(select_loader(&versions, "1.21.4", None).unwrap(), "54.1.22");
    assert_eq!(
        select_loader(&versions, "1.21.4", Some("1.21.4-54.1.6")).unwrap(),
        "54.1.6"
    );
    assert!(select_loader(&versions, "1.21.4", Some("../bad")).is_err());
}

#[test]
fn builds_forge_version_id_and_installer_url() {
    let release = release(
        "https://maven.minecraftforge.net/",
        "1.21.4",
        "54.1.22",
    )
    .unwrap();
    assert_eq!(release.version_id, "1.21.4-forge-54.1.22");
    assert_eq!(
        release.installer_url,
        "https://maven.minecraftforge.net/net/minecraftforge/forge/1.21.4-54.1.22/forge-1.21.4-54.1.22-installer.jar"
    );
}
