//! Loader instance placeholder for Forge and NeoForge.


use less_core::Loader;
use less_error::{Error, Result};
use less_minecraft::{MinecraftApi, Platform, ResolvedVersion, VersionDetails};

use crate::instance::LoaderInstance;
use crate::types::InstanceSpec;

/// Concrete Forge or NeoForge instance metadata.
///
/// Forge and NeoForge launch resolution is handled by the launch worker's installer flow because
/// those loaders generate version metadata and patched artifacts during installation. This type
/// keeps the provider/factory abstraction coherent without pretending to resolve them as vanilla.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModdedInstance {
    spec: InstanceSpec,
}

impl ModdedInstance {
    /// Creates a validated Forge/NeoForge instance from a spec.
    pub fn from_spec(spec: InstanceSpec) -> Result<Self> {
        if !matches!(spec.loader, Loader::Forge | Loader::NeoForge) {
            return Err(Error::Unsupported(format!(
                "{} is not a Forge or NeoForge loader",
                spec.loader
            )));
        }
        spec.validate()?;
        Ok(ModdedInstance { spec })
    }

    /// Instance specification.
    pub fn spec(&self) -> &InstanceSpec {
        &self.spec
    }
}

impl LoaderInstance for ModdedInstance {
    fn spec(&self) -> &InstanceSpec {
        &self.spec
    }

    fn resolve_from_details(
        &self,
        _details: &VersionDetails,
        _platform: &Platform,
    ) -> Result<ResolvedVersion> {
        Err(Error::Unsupported(format!(
            "{} launch resolution runs through the installer launch flow",
            self.spec.loader
        )))
    }

    fn resolve(&self, _api: &MinecraftApi, _platform: &Platform) -> Result<ResolvedVersion> {
        Err(Error::Unsupported(format!(
            "{} launch resolution runs through the installer launch flow",
            self.spec.loader
        )))
    }
}

#[cfg(test)]
#[path = "test_modded_instance.rs"]
mod tests;
