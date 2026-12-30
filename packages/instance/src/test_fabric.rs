use super::*;

#[test]
fn fabric_instance_rejects_non_fabric_specs() {
    let vanilla = InstanceSpec::vanilla("vanilla-1", "Vanilla", "1.21.4");
    assert!(FabricInstance::from_spec(vanilla).is_err());
    let fabric = InstanceSpec::new("fabric-1", "Fabric", "1.21.4", Loader::Fabric)
        .with_provider("fabric")
        .with_loader_version(Some("0.16.9".into()));
    let instance = FabricInstance::from_spec(fabric).unwrap();
    assert_eq!(instance.loader(), Loader::Fabric);
    assert_eq!(instance.spec().loader_version.as_deref(), Some("0.16.9"));
}

#[test]
fn explicit_loader_version_is_validated_without_network() {
    let api = MinecraftApi::new();
    let explicit = FabricInstance::from_spec(
        InstanceSpec::new("fabric-1", "Fabric", "1.21.4", Loader::Fabric)
            .with_provider("fabric")
            .with_loader_version(Some("0.16.9".into())),
    )
    .unwrap();
    assert_eq!(explicit.resolve_loader_version(&api).unwrap(), "0.16.9");

    let unsafe_token = FabricInstance::from_spec(
        InstanceSpec::new("fabric-2", "Fabric", "1.21.4", Loader::Fabric)
            .with_provider("fabric")
            .with_loader_version(Some("../0.1".into())),
    )
    .unwrap();
    assert!(unsafe_token.resolve_loader_version(&api).is_err());
}

#[test]
fn resolve_from_details_checks_minecraft_version() {
    let instance = FabricInstance::from_spec(
        InstanceSpec::new("fabric-1", "Fabric", "1.21.4", Loader::Fabric)
            .with_provider("fabric"),
    )
    .unwrap();
    let matching = VersionDetails {
        id: "1.21.4".into(),
        main_class: "net.minecraft.client.main.Main".into(),
        ..VersionDetails::default()
    };
    assert!(instance
        .resolve_from_details(&matching, &Platform::linux())
        .is_ok());
    let mismatched = VersionDetails {
        id: "1.20.1".into(),
        ..VersionDetails::default()
    };
    assert!(instance
        .resolve_from_details(&mismatched, &Platform::linux())
        .is_err());
}
