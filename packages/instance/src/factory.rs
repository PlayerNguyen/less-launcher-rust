//! Loader registry: loader options the launcher can offer and concrete instance factory.

use less_core::Loader;
use less_error::Result;

use crate::fabric::FabricInstance;
use crate::instance::LoaderInstance;
use crate::modded_instance::ModdedInstance;
use crate::types::InstanceSpec;
use crate::vanilla::VanillaInstance;

/// Loaders that currently have a concrete implementation.
pub const SUPPORTED_LOADERS: &[Loader] =
    &[Loader::Vanilla, Loader::Fabric, Loader::Forge, Loader::NeoForge];

/// Returns the loader options the launcher can offer right now.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// A static slice of loaders with concrete implementations.
///
/// # Examples
///
/// ```rust,ignore
/// let loaders = available_loaders();
/// ```
pub fn available_loaders() -> &'static [Loader] {
    SUPPORTED_LOADERS
}

/// Returns `true` when `loader` has a concrete instance implementation.
///
/// # Arguments
///
/// * `loader` - Loader variant to check.
///
/// # Returns
///
/// `true` when the loader appears in the supported loader list.
///
/// # Examples
///
/// ```rust,ignore
/// assert!(is_loader_supported(Loader::Fabric));
/// ```
pub fn is_loader_supported(loader: Loader) -> bool {
    available_loaders().contains(&loader)
}

/// Builds the concrete instance implementation matching `spec.loader`.
///
/// Returns [`Error::Unsupported`] when the loader is recognised by `less-core` but has no
/// concrete implementation yet (Fabric, Quilt, Forge, NeoForge).
///
/// # Arguments
///
/// * `spec` - Instance specification selecting the loader implementation.
///
/// # Returns
///
/// A boxed [`LoaderInstance`] for the spec's loader, or an error when creation fails.
///
/// # Examples
///
/// ```rust,ignore
/// let instance = create_instance(InstanceSpec::vanilla("v1", "Vanilla", "1.21.4"))?;
/// ```
pub fn create_instance(spec: InstanceSpec) -> Result<Box<dyn LoaderInstance>> {
    match spec.loader {
        Loader::Vanilla => Ok(Box::new(VanillaInstance::from_spec(spec)?)),
        Loader::Fabric => Ok(Box::new(FabricInstance::from_spec(spec)?)),
        Loader::Forge | Loader::NeoForge => Ok(Box::new(ModdedInstance::from_spec(spec)?)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_all_supported_loaders() {
        for loader in [Loader::Vanilla, Loader::Fabric, Loader::Forge, Loader::NeoForge] {
            assert!(available_loaders().contains(&loader));
            assert!(is_loader_supported(loader));
        }
    }

    #[test]
    fn factory_builds_each_supported_loader() {
        let vanilla = InstanceSpec::vanilla("v1", "Vanilla", "1.21.4");
        assert_eq!(create_instance(vanilla).unwrap().loader(), Loader::Vanilla);
        let fabric = InstanceSpec::new("f1", "Fabric", "1.21.4", Loader::Fabric);
        assert_eq!(create_instance(fabric).unwrap().loader(), Loader::Fabric);
        let forge = InstanceSpec::new("g1", "Forge", "1.21.4", Loader::Forge);
        assert_eq!(create_instance(forge).unwrap().loader(), Loader::Forge);
        let neoforge = InstanceSpec::new("n1", "Neo", "1.21.1", Loader::NeoForge);
        assert_eq!(create_instance(neoforge).unwrap().loader(), Loader::NeoForge);
    }
}
