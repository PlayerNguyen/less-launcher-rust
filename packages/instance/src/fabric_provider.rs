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
    /// Creates a provider with the default Minecraft version list.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A [`FabricInstanceProvider`] equivalent to [`FabricInstanceProvider::new`].
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let provider = FabricInstanceProvider::default();
    /// ```
    fn default() -> Self {
        Self::new()
    }
}

impl FabricInstanceProvider {
    /// Stable provider id.
    pub const ID: &'static str = FABRIC_PROVIDER_ID;

    /// Creates a provider using the built-in fallback Minecraft release list.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A [`FabricInstanceProvider`] using the built-in Minecraft versions.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let provider = FabricInstanceProvider::new();
    /// ```
    pub fn new() -> Self {
        Self::with_versions(MINECRAFT_VERSIONS.iter().copied())
    }

    /// Creates a provider from an ordered Minecraft version list (newest first).
    ///
    /// # Arguments
    ///
    /// * `versions` - Iterator of Minecraft version strings, newest first.
    ///
    /// # Returns
    ///
    /// A [`FabricInstanceProvider`] with normalized, deduplicated versions.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let provider = FabricInstanceProvider::with_versions(["1.21.4", "1.20.1"]);
    /// ```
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
    ///
    /// # Arguments
    ///
    /// * `minecraft_version` - Minecraft version to query Fabric Meta for.
    ///
    /// # Returns
    ///
    /// A list of compatible Fabric Loader version strings, or an error on network/parse failure.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let loaders = FabricInstanceProvider::fetch_loader_versions("1.21.4")?;
    /// ```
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
    /// Returns the stable Fabric provider id.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The static provider id `fabric`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let id = provider.id();
    /// ```
    fn id(&self) -> &'static str {
        Self::ID
    }

    /// Builds the Fabric creation wizard definition.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// An [`InstanceWizard`] with name, Minecraft version and optional Fabric Loader fields.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let wizard = provider.wizard();
    /// ```
    fn wizard(&self) -> InstanceWizard {
        modded_wizard(&self.versions, ARG_FABRIC_LOADER_VERSION)
    }

    /// Validates wizard values and builds a Fabric instance specification.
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
