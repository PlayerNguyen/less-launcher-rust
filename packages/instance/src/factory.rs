//! Loader registry: loader options the launcher can offer and concrete instance factory.

use less_core::Loader;
use less_error::{Error, Result};

use crate::fabric::FabricInstance;
use crate::instance::LoaderInstance;
use crate::types::InstanceSpec;
use crate::vanilla::VanillaInstance;

/// Loaders that currently have a concrete implementation.
///
/// Extend this list when adding Quilt, Forge or NeoForge support.
pub const SUPPORTED_LOADERS: &[Loader] = &[Loader::Vanilla, Loader::Fabric];

/// Returns the loader options the launcher can offer right now.
pub fn available_loaders() -> &'static [Loader] {
    SUPPORTED_LOADERS
}

/// Returns `true` when `loader` has a concrete instance implementation.
pub fn is_loader_supported(loader: Loader) -> bool {
    available_loaders().contains(&loader)
}

/// Builds the concrete instance implementation matching `spec.loader`.
///
/// Returns [`Error::Unsupported`] when the loader is recognised by `less-core` but has no
/// concrete implementation yet (Fabric, Quilt, Forge, NeoForge).
pub fn create_instance(spec: InstanceSpec) -> Result<Box<dyn LoaderInstance>> {
    match spec.loader {
        Loader::Vanilla => Ok(Box::new(VanillaInstance::from_spec(spec)?)),
        Loader::Fabric => Ok(Box::new(FabricInstance::from_spec(spec)?)),
        other => Err(Error::Unsupported(format!(
            "{other} instances are not implemented yet"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_vanilla_and_fabric_loaders() {
        assert!(available_loaders().contains(&Loader::Vanilla));
        assert!(is_loader_supported(Loader::Vanilla));
        assert!(is_loader_supported(Loader::Fabric));
        assert!(!is_loader_supported(Loader::Forge));
        assert!(!is_loader_supported(Loader::NeoForge));
    }

    #[test]
    fn factory_builds_vanilla_and_fabric_and_rejects_unimplemented_loaders() {
        let spec = InstanceSpec::vanilla("v1", "Vanilla", "1.21.4");
        let instance = create_instance(spec).unwrap();
        assert_eq!(instance.loader(), Loader::Vanilla);
        assert_eq!(instance.id(), "v1");

        let fabric = InstanceSpec::new("f1", "Fabric", "1.21.4", Loader::Fabric);
        let instance = create_instance(fabric).unwrap();
        assert_eq!(instance.loader(), Loader::Fabric);

        let forge = InstanceSpec::new("g1", "Forge", "1.21.4", Loader::Forge);
        assert!(matches!(create_instance(forge), Err(Error::Unsupported(_))));
    }
}
