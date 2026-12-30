use super::*;

#[test]
fn modded_instance_accepts_forge_and_neoforge_only() {
    let forge = ModdedInstance::from_spec(
        InstanceSpec::new("forge-1", "Forge", "1.21.4", Loader::Forge),
    )
    .unwrap();
    assert_eq!(forge.spec().loader, Loader::Forge);
    let neoforge = ModdedInstance::from_spec(
        InstanceSpec::new("neoforge-1", "Neo", "1.21.1", Loader::NeoForge),
    )
    .unwrap();
    assert_eq!(neoforge.spec().loader, Loader::NeoForge);
    assert!(ModdedInstance::from_spec(InstanceSpec::vanilla("v", "V", "1.21.4")).is_err());
}
