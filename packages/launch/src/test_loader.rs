use super::*;

#[test]
fn all_known_loaders_are_supported() {
    for loader in [
        Loader::Vanilla,
        Loader::Fabric,
        Loader::Forge,
        Loader::NeoForge,
    ] {
        assert!(ensure_loader_supported(loader).is_ok());
    }
    assert_eq!(profile_version_id("1.21.4", Loader::Vanilla), "1.21.4");
    assert_eq!(profile_version_id("1.21.4", Loader::Fabric), "1.21.4");
}
