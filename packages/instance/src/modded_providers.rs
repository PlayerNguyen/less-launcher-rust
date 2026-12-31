//! Forge and NeoForge instance providers.

use less_core::Loader;
use less_error::Result;

use crate::modded_provider::{modded_spec, modded_wizard, VersionList};
use crate::provider::{InstanceProvider, InstanceWizard, WizardValues};
use crate::types::InstanceSpec;
use crate::vanilla_provider::MINECRAFT_VERSIONS;

/// Stable provider id persisted with Forge instances.
pub const FORGE_PROVIDER_ID: &str = "forge";
/// Wizard argument id for the optional Forge loader version.
pub const ARG_FORGE_LOADER_VERSION: &str = "forge_loader_version";
/// Stable provider id persisted with NeoForge instances.
pub const NEOFORGE_PROVIDER_ID: &str = "neoforge";
/// Wizard argument id for the optional NeoForge loader version.
pub const ARG_NEOFORGE_LOADER_VERSION: &str = "neoforge_loader_version";

macro_rules! modded_provider {
    ($name:ident, $id:expr, $loader:expr, $arg:expr) => {
        /// Instance provider for modded Minecraft releases.
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct $name {
            versions: Vec<String>,
        }

        impl Default for $name {
            /// Creates a provider with the default Minecraft version list.
            ///
            /// # Arguments
            ///
            /// No arguments.
            ///
            /// # Returns
            ///
            /// A provider equivalent to `Self::new()`.
            ///
            /// # Examples
            ///
            /// ```rust,ignore
            /// let provider = ForgeInstanceProvider::default();
            /// ```
            fn default() -> Self {
                Self::new()
            }
        }

        impl $name {
            /// Creates a provider using the built-in fallback Minecraft release list.
            ///
            /// # Arguments
            ///
            /// No arguments.
            ///
            /// # Returns
            ///
            /// A provider using the built-in Minecraft versions.
            ///
            /// # Examples
            ///
            /// ```rust,ignore
            /// let provider = ForgeInstanceProvider::new();
            /// ```
            pub fn new() -> Self {
                Self::with_versions(MINECRAFT_VERSIONS.iter().copied())
            }

            /// Creates a provider from an ordered Minecraft version list.
            ///
            /// # Arguments
            ///
            /// * `versions` - Iterator of Minecraft version strings, newest first.
            ///
            /// # Returns
            ///
            /// A provider with normalized, deduplicated versions.
            ///
            /// # Examples
            ///
            /// ```rust,ignore
            /// let provider = ForgeInstanceProvider::with_versions(["1.21.4"]);
            /// ```
            pub fn with_versions<I, S>(versions: I) -> Self
            where
                I: IntoIterator<Item = S>,
                S: Into<String>,
            {
                $name {
                    versions: VersionList::collect(versions),
                }
            }
        }

        impl InstanceProvider for $name {
            /// Returns the stable provider id.
            ///
            /// # Arguments
            ///
            /// No arguments.
            ///
            /// # Returns
            ///
            /// The static provider id string for this loader.
            ///
            /// # Examples
            ///
            /// ```rust,ignore
            /// let id = provider.id();
            /// ```
            fn id(&self) -> &'static str {
                $id
            }

            /// Builds the provider's creation wizard definition.
            ///
            /// # Arguments
            ///
            /// No arguments.
            ///
            /// # Returns
            ///
            /// An [`InstanceWizard`] with name, Minecraft version and optional loader fields.
            ///
            /// # Examples
            ///
            /// ```rust,ignore
            /// let wizard = provider.wizard();
            /// ```
            fn wizard(&self) -> InstanceWizard {
                modded_wizard(&self.versions, $arg)
            }

            /// Validates wizard values and builds an instance specification.
            ///
            /// # Arguments
            ///
            /// * `instance_id` - Identifier to assign to the new instance.
            /// * `values` - Wizard field values submitted by the user.
            ///
            /// # Returns
            ///
            /// A validated [`InstanceSpec`], or an error when required values are missing or invalid.
            ///
            /// # Examples
            ///
            /// ```rust,ignore
            /// let spec = provider.create_spec("my-instance", &values)?;
            /// ```
            fn create_spec(&self, instance_id: &str, values: &WizardValues) -> Result<InstanceSpec> {
                modded_spec(instance_id, values, &self.versions, $loader, $id, $arg)
            }
        }
    };
}

modded_provider!(
    ForgeInstanceProvider,
    FORGE_PROVIDER_ID,
    Loader::Forge,
    ARG_FORGE_LOADER_VERSION
);
modded_provider!(
    NeoForgeInstanceProvider,
    NEOFORGE_PROVIDER_ID,
    Loader::NeoForge,
    ARG_NEOFORGE_LOADER_VERSION
);

#[cfg(test)]
#[path = "test_modded_providers.rs"]
mod tests;
