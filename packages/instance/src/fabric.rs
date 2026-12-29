//! Concrete Fabric Minecraft instance implementation.

use less_core::Loader;
use less_error::{Error, Result};
use less_minecraft::fabric::{
    FABRIC_META_BASE_URL, FabricLoaderEntry, loader_list_url, profile_url, select_loader,
    validate_version_token,
};
use less_minecraft::{
    MinecraftApi, Platform, ResolvedVersion, VersionDetails, resolve::resolve_inheritance,
    resolve::resolve_version,
};

use crate::instance::LoaderInstance;
use crate::types::InstanceSpec;

/// Concrete Fabric Minecraft instance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FabricInstance {
    spec: InstanceSpec,
}

impl FabricInstance {
    /// Creates a Fabric instance from an existing spec.
    pub fn from_spec(spec: InstanceSpec) -> Result<Self> {
        if spec.loader != Loader::Fabric {
            return Err(Error::Unsupported(format!(
                "{} is not a Fabric loader",
                spec.loader
            )));
        }
        spec.validate()?;
        Ok(FabricInstance { spec })
    }

    /// Instance specification.
    pub fn spec(&self) -> &InstanceSpec {
        &self.spec
    }

    /// Resolves an explicit loader version, or asks Fabric Meta for the newest stable build.
    pub fn resolve_loader_version(&self, api: &MinecraftApi) -> Result<String> {
        if let Some(version) = self
            .spec
            .loader_version
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            validate_version_token(version, "Fabric Loader version")?;
            return Ok(version.to_string());
        }
        let url = loader_list_url(FABRIC_META_BASE_URL, self.minecraft_version());
        let entries: Vec<FabricLoaderEntry> = api.fetch_json(&url)?;
        select_loader(&entries, None)
    }
}

impl LoaderInstance for FabricInstance {
    fn spec(&self) -> &InstanceSpec {
        &self.spec
    }

    fn resolve_from_details(
        &self,
        details: &VersionDetails,
        platform: &Platform,
    ) -> Result<ResolvedVersion> {
        if details.id != self.spec.minecraft_version {
            return Err(Error::InvalidInput(format!(
                "version mismatch: instance expects {}, got {}",
                self.spec.minecraft_version, details.id
            )));
        }
        resolve_version(details, platform)
    }

    fn resolve(&self, api: &MinecraftApi, platform: &Platform) -> Result<ResolvedVersion> {
        let loader = self.resolve_loader_version(api)?;
        let url = profile_url(FABRIC_META_BASE_URL, self.minecraft_version(), &loader);
        let profile: VersionDetails = api.fetch_json(&url)?;
        if let Some(parent) = &profile.inherits_from
            && parent != self.minecraft_version()
        {
            return Err(Error::InvalidInput(format!(
                "Fabric profile inherits from {parent}, expected {}",
                self.minecraft_version()
            )));
        }
        let merged = resolve_inheritance(profile, |parent_id| {
            api.fetch_version_chain(parent_id)
        })?;
        resolve_version(&merged, platform)
    }
}

#[cfg(test)]
#[path = "test_fabric.rs"]
mod tests;
