use super::*;
use crate::provider::WizardArgumentKind;
use less_core::Loader;

#[test]
fn fabric_wizard_exposes_name_version_and_optional_loader() {
    let provider = FabricInstanceProvider::new();
    assert_eq!(provider.id(), "fabric");
    let wizard = provider.wizard();
    assert_eq!(wizard.arguments.len(), 3);
    assert_eq!(wizard.argument("name").unwrap().kind, WizardArgumentKind::Text);
    let version = wizard.argument("minecraft_version").unwrap();
    assert_eq!(
        version.default_value.as_deref(),
        Some(MINECRAFT_VERSIONS[0])
    );
    let loader = wizard.argument(ARG_FABRIC_LOADER_VERSION).unwrap();
    assert!(!loader.required);
    assert_eq!(loader.default_value.as_deref(), Some(""));
}

#[test]
fn fabric_provider_builds_spec_and_validates_loader() {
    let provider = FabricInstanceProvider::new();
    let values = WizardValues::from([
        ("name".to_string(), "  Fabric Sky  ".to_string()),
        ("minecraft_version".to_string(), "1.20.1".to_string()),
        (ARG_FABRIC_LOADER_VERSION.to_string(), "0.16.9".to_string()),
    ]);
    let spec = provider.create_spec("fabric-1", &values).unwrap();
    assert_eq!(spec.name, "Fabric Sky");
    assert_eq!(spec.minecraft_version, "1.20.1");
    assert_eq!(spec.loader, Loader::Fabric);
    assert_eq!(spec.provider, "fabric");
    assert_eq!(spec.loader_version.as_deref(), Some("0.16.9"));

    let empty_loader = WizardValues::from([
        ("name".to_string(), "Auto".to_string()),
        ("minecraft_version".to_string(), "1.21.4".to_string()),
    ]);
    assert_eq!(
        provider
            .create_spec("fabric-2", &empty_loader)
            .unwrap()
            .loader_version,
        None
    );

    let bad_loader = WizardValues::from([
        ("name".to_string(), "Bad".to_string()),
        ("minecraft_version".to_string(), "1.21.4".to_string()),
        (ARG_FABRIC_LOADER_VERSION.to_string(), "../0.1".to_string()),
    ]);
    assert!(provider.create_spec("fabric-3", &bad_loader).is_err());
}
