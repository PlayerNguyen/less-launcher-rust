use super::*;
use crate::provider::WizardArgumentKind;

fn spec_for(
    provider: &dyn InstanceProvider,
    name: &str,
    version: &str,
    arg: &str,
    loader_version: &str,
) -> InstanceSpec {
    let values = WizardValues::from([
        ("name".to_string(), name.to_string()),
        ("minecraft_version".to_string(), version.to_string()),
        (arg.to_string(), loader_version.to_string()),
    ]);
    provider.create_spec("test-1", &values).unwrap()
}

#[test]
fn forge_provider_builds_spec_and_exposes_loader_argument() {
    let provider = ForgeInstanceProvider::new();
    assert_eq!(provider.id(), "forge");
    assert_eq!(
        provider
            .wizard()
            .argument(ARG_FORGE_LOADER_VERSION)
            .unwrap()
            .kind,
        WizardArgumentKind::Text
    );
    let spec = spec_for(&provider, "Forge SMP", "1.20.1", ARG_FORGE_LOADER_VERSION, "47.4.32");
    assert_eq!(spec.loader, Loader::Forge);
    assert_eq!(spec.provider, "forge");
    assert_eq!(spec.loader_version.as_deref(), Some("47.4.32"));
}

#[test]
fn neoforge_provider_builds_spec_and_validates_input() {
    let provider = NeoForgeInstanceProvider::new();
    assert_eq!(provider.id(), "neoforge");
    let spec = spec_for(
        &provider,
        "Neo SMP",
        "1.21.1",
        ARG_NEOFORGE_LOADER_VERSION,
        "21.1.269",
    );
    assert_eq!(spec.loader, Loader::NeoForge);
    assert_eq!(spec.provider, "neoforge");

    let bad_loader = WizardValues::from([
        ("name".to_string(), "Bad".to_string()),
        ("minecraft_version".to_string(), "1.21.4".to_string()),
        (ARG_NEOFORGE_LOADER_VERSION.to_string(), "../bad".to_string()),
    ]);
    assert!(provider.create_spec("neoforge-2", &bad_loader).is_err());
    let bad_version = WizardValues::from([
        ("name".to_string(), "Bad".to_string()),
        ("minecraft_version".to_string(), "9.9.9".to_string()),
    ]);
    assert!(provider.create_spec("neoforge-3", &bad_version).is_err());
}
