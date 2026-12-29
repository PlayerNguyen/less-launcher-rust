//! Fabric instance provider and creation wizard metadata.

use less_core::Loader;
use less_error::Result;
use less_minecraft::MinecraftApi;
use less_minecraft::fabric::{FabricLoaderEntry, loader_list_url};

use crate::modded_provider::{modded_spec, modded_wizard, VersionList};
use crate::provider::{InstanceProvider, InstanceWizard, WizardValues};
use crate::types::InstanceSpec;
use crate::vanilla_provider::MINECRAFT_VERSIONS;

/// Stable provider id persisted with Fabric instances.
pub const FABRIC_PROVIDER_ID: &str = "fabric";
/// Wizard argument id for the optional Fabric Loader version.
pub const ARG_FABRIC_LOADER_VERSION: &str = "fabric_loader_version";

/// Instance provider for Fabric modded Minecraft releases.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FabricInstanceProvider {
    versions: Vec<String>,
}

impl Default for FabricInstanceProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl FabricInstanceProvider {
    /// Stable provider id.
    pub const ID: &'static str = FABRIC_PROVIDER_ID;

    /// Creates a provider using the built-in fallback Minecraft release list.
    pub fn new() -> Self {
        Self::with_versions(MINECRAFT_VERSIONS.iter().copied())
    }

    /// Creates a provider from an ordered Minecraft version list (newest first).
    pub fn with_versions<I, S>(versions: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        FabricInstanceProvider {
            versions: VersionList::collect(versions),
        }
    }

    /// Fetches Fabric Loader versions compatible with `minecraft_version`.
    pub fn fetch_loader_versions(minecraft_version: &str) -> Result<Vec<String>> {
        let url = loader_list_url(
            less_minecraft::fabric::FABRIC_META_BASE_URL,
            minecraft_version,
        );
        let entries: Vec<FabricLoaderEntry> = MinecraftApi::new().fetch_json(&url)?;
        Ok(entries
            .into_iter()
            .map(|entry| entry.loader.version)
            .collect())
    }
}

impl InstanceProvider for FabricInstanceProvider {
    fn id(&self) -> &'static str {
        Self::ID
    }

    fn wizard(&self) -> InstanceWizard {
        modded_wizard(&self.versions, ARG_FABRIC_LOADER_VERSION)
    }

    fn create_spec(&self, instance_id: &str, values: &WizardValues) -> Result<InstanceSpec> {
        modded_spec(
            instance_id,
            values,
            &self.versions,
            Loader::Fabric,
            Self::ID,
            ARG_FABRIC_LOADER_VERSION,
        )
    }
}

#[cfg(test)]
#[path = "test_fabric_provider.rs"]
mod tests;
