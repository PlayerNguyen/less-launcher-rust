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
    ///
    /// # Arguments
    ///
    /// * `spec` - Instance specification whose loader must be Forge or NeoForge.
    ///
    /// # Returns
    ///
    /// The validated instance, or an error if the loader is unsupported or the spec is invalid.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let instance = ModdedInstance::from_spec(spec)?;
    /// ```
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
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A reference to the stored instance specification.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let spec = instance.spec();
    /// ```
    pub fn spec(&self) -> &InstanceSpec {
        &self.spec
    }
}

impl LoaderInstance for ModdedInstance {
    /// Identity and version metadata of the instance.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A reference to the stored Forge or NeoForge instance specification.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let spec = instance.spec();
    /// ```
    fn spec(&self) -> &InstanceSpec {
        &self.spec
    }

    /// Resolves an already-fetched version/profile JSON into libraries, natives and arguments.
    ///
    /// # Arguments
    ///
    /// * `_details` - Ignored because modded resolution runs through the installer flow.
    /// * `_platform` - Ignored because modded resolution runs through the installer flow.
    ///
    /// # Returns
    ///
    /// Always returns [`Error::Unsupported`] for Forge and NeoForge instances.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let result = instance.resolve_from_details(&details, &platform);
    /// assert!(result.is_err());
    /// ```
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

    /// Fetches the version metadata through `api` and resolves it for `platform`.
    ///
    /// # Arguments
    ///
    /// * `_api` - Ignored because modded resolution runs through the installer flow.
    /// * `_platform` - Ignored because modded resolution runs through the installer flow.
    ///
    /// # Returns
    ///
    /// Always returns [`Error::Unsupported`] for Forge and NeoForge instances.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let result = instance.resolve(&api, &platform);
    /// assert!(result.is_err());
    /// ```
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
