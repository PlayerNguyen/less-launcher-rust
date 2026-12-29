use super::*;

#[test]
fn vanilla_and_fabric_are_supported_and_other_loaders_report_clear_errors() {
    assert!(ensure_loader_supported(Loader::Vanilla).is_ok());
    assert!(ensure_loader_supported(Loader::Fabric).is_ok());
    let err = ensure_loader_supported(Loader::Forge).unwrap_err();
    assert!(err.to_string().contains("Forge"));
    assert_eq!(profile_version_id("1.21.4", Loader::Vanilla), "1.21.4");
    assert_eq!(profile_version_id("1.21.4", Loader::Fabric), "1.21.4");
}
