use super::*;

#[test]
fn vanilla_is_supported_and_other_loaders_report_clear_errors() {
    assert!(ensure_loader_supported(Loader::Vanilla).is_ok());
    let err = ensure_loader_supported(Loader::Fabric).unwrap_err();
    assert!(err.to_string().contains("Fabric"));
    assert_eq!(profile_version_id("1.21.4", Loader::Vanilla), "1.21.4");
}
