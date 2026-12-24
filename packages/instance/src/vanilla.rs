//! Concrete vanilla Minecraft instance implementation.

use less_core::Loader;
use less_error::{Error, Result};
use less_minecraft::{Platform, ResolvedVersion, VersionDetails, resolve_version};

use crate::instance::LoaderInstance;
use crate::types::InstanceSpec;

/// Concrete vanilla Minecraft instance.
///
/// Wraps the instance metadata and resolves/launches it through `less-minecraft`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VanillaInstance {
    spec: InstanceSpec,
}

impl VanillaInstance {
    /// Creates a validated vanilla instance from id, display name and Minecraft version.
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        minecraft_version: impl Into<String>,
    ) -> Result<Self> {
        Self::from_spec(InstanceSpec::vanilla(id, name, minecraft_version))
    }

    /// Creates a vanilla instance from an existing spec.
    ///
    /// Returns [`Error::Unsupported`] when the spec's loader is not [`Loader::Vanilla`].
    pub fn from_spec(spec: InstanceSpec) -> Result<Self> {
        if spec.loader != Loader::Vanilla {
            return Err(Error::Unsupported(format!(
                "{} is not a vanilla loader",
                spec.loader
            )));
        }
        spec.validate()?;
        Ok(VanillaInstance { spec })
    }

    /// Converts a `less-core` domain instance into a vanilla instance.
    ///
    /// Returns [`Error::Unsupported`] for non-vanilla loaders.
    pub fn from_core(instance: &less_core::Instance) -> Result<Self> {
        if instance.loader != Loader::Vanilla {
            return Err(Error::Unsupported(format!(
                "{} instances are not supported by VanillaInstance",
                instance.loader
            )));
        }
        Self::new(&instance.id, &instance.name, &instance.version)
    }

    /// Returns the instance metadata.
    pub fn spec(&self) -> &InstanceSpec {
        &self.spec
    }

    /// Validates that a version JSON matches this instance's Minecraft version, then resolves it.
    ///
    /// Returns [`Error::InvalidInput`] when `details.id` differs from
    /// [`InstanceSpec::minecraft_version`].
    pub fn resolve_details(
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
}

impl LoaderInstance for VanillaInstance {
    fn spec(&self) -> &InstanceSpec {
        &self.spec
    }

    fn resolve_from_details(
        &self,
        details: &VersionDetails,
        platform: &Platform,
    ) -> Result<ResolvedVersion> {
        self.resolve_details(details, platform)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use less_core::Instance as CoreInstance;
    use less_minecraft::Platform;

    fn details(id: &str) -> VersionDetails {
        serde_json::from_value(serde_json::json!({
            "id": id,
            "type": "release",
            "mainClass": "net.minecraft.client.main.Main",
            "assets": "19",
            "assetIndex": { "id": "19", "url": "https://example.invalid/19.json" },
            "downloads": {
                "client": { "url": "https://example.invalid/client.jar", "sha1": "c", "size": 1 }
            },
            "libraries": [
                {
                    "name": "com.example:lib:1.0",
                    "downloads": { "artifact": { "url": "https://example.invalid/lib.jar" } }
                }
            ]
        }))
        .unwrap()
    }

    #[test]
    fn creates_vanilla_instance_and_rejects_other_loaders() {
        let instance = VanillaInstance::new("vanilla-1214", "Vanilla SMP", "1.21.4").unwrap();
        assert_eq!(instance.loader(), Loader::Vanilla);
        assert_eq!(instance.id(), "vanilla-1214");
        assert_eq!(instance.minecraft_version(), "1.21.4");

        let core_fabric = CoreInstance {
            id: "fabric-cobblemon".into(),
            name: "Fabric Cobblemon".into(),
            version: "1.20.1".into(),
            loader: Loader::Fabric,
            ram_gb: 8,
            playtime_hours: 118.2,
            last_played: String::new(),
            description: String::new(),
        };
        assert!(matches!(
            VanillaInstance::from_core(&core_fabric),
            Err(Error::Unsupported(_))
        ));
        assert!(matches!(
            VanillaInstance::from_spec(InstanceSpec::new("f", "F", "1.21.4", Loader::Fabric)),
            Err(Error::Unsupported(_))
        ));
    }

    #[test]
    fn resolves_details_for_matching_version_only() {
        let instance = VanillaInstance::new("vanilla-1214", "Vanilla SMP", "1.21.4").unwrap();
        let resolved = instance
            .resolve_details(&details("1.21.4"), &Platform::windows())
            .unwrap();
        assert_eq!(resolved.id, "1.21.4");
        assert_eq!(resolved.main_class, "net.minecraft.client.main.Main");
        assert_eq!(resolved.artifact_libraries().count(), 1);

        assert!(matches!(
            instance.resolve_details(&details("1.20.1"), &Platform::windows()),
            Err(Error::InvalidInput(_))
        ));
    }

    #[test]
    fn converts_core_vanilla_instance_and_builds_default_paths() {
        let core_vanilla = CoreInstance {
            id: "vanilla-1214".into(),
            name: "Vanilla SMP".into(),
            version: "1.21.4".into(),
            loader: Loader::Vanilla,
            ram_gb: 6,
            playtime_hours: 42.5,
            last_played: String::new(),
            description: String::new(),
        };
        let instance = VanillaInstance::from_core(&core_vanilla).unwrap();
        let paths = instance.default_paths("java".into(), std::path::Path::new(".minecraft"));
        assert_eq!(paths.game_dir, std::path::PathBuf::from(".minecraft/instances/vanilla-1214"));
        assert_eq!(paths.natives_dir, std::path::PathBuf::from(".minecraft/natives"));
    }
}
