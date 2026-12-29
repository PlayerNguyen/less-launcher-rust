//! Fabric instance provider and creation wizard metadata.

use less_error::{Error, Result};
use less_minecraft::MinecraftApi;
use less_minecraft::fabric::{FabricLoaderEntry, loader_list_url, validate_version_token};

use crate::provider::{
    InstanceProvider, InstanceWizard, WizardArgument, WizardOption, WizardValues,
};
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
        let mut list: Vec<String> = Vec::new();
        for raw in versions {
            let raw = raw.into();
            let version = raw.trim();
            if !version.is_empty() && !list.iter().any(|existing| existing == version) {
                list.push(version.to_string());
            }
        }
        if list.is_empty() {
            list = MINECRAFT_VERSIONS
                .iter()
                .map(|version| (*version).to_string())
                .collect();
        }
        FabricInstanceProvider { versions: list }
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
        let options = self
            .versions
            .iter()
            .map(|version| WizardOption::new(version.clone(), version.clone()))
            .collect();
        let version = WizardArgument::select("minecraft_version", options)
            .default_value(self.versions[0].clone());
        InstanceWizard::new(vec![
            WizardArgument::text("name"),
            version,
            WizardArgument::text(ARG_FABRIC_LOADER_VERSION)
                .required(false)
                .default_value(""),
        ])
    }

    fn create_spec(&self, instance_id: &str, values: &WizardValues) -> Result<InstanceSpec> {
        let name = values
            .get("name")
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
            .ok_or_else(|| Error::MissingField("instance name".to_string()))?;
        let version = values
            .get("minecraft_version")
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
            .ok_or_else(|| Error::MissingField("minecraft version".to_string()))?;
        if !self.versions.iter().any(|known| known == version) {
            return Err(Error::InvalidInput(format!(
                "unsupported Minecraft version: {version}"
            )));
        }
        let loader_version = values
            .get(ARG_FABRIC_LOADER_VERSION)
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());
        if let Some(loader) = &loader_version {
            validate_version_token(loader, "Fabric Loader version")?;
        }
        let spec = InstanceSpec::new(instance_id, name, version, less_core::Loader::Fabric)
            .with_provider(Self::ID)
            .with_loader_version(loader_version);
        spec.validate()?;
        Ok(spec)
    }
}

#[cfg(test)]
#[path = "test_fabric_provider.rs"]
mod tests;
