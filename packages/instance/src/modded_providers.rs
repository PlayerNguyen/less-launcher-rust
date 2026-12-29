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
            fn default() -> Self {
                Self::new()
            }
        }

        impl $name {
            /// Creates a provider using the built-in fallback Minecraft release list.
            pub fn new() -> Self {
                Self::with_versions(MINECRAFT_VERSIONS.iter().copied())
            }

            /// Creates a provider from an ordered Minecraft version list.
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
            fn id(&self) -> &'static str {
                $id
            }

            fn wizard(&self) -> InstanceWizard {
                modded_wizard(&self.versions, $arg)
            }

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
