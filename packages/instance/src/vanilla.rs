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
    ///
    /// # Arguments
    ///
    /// * `id` - Unique instance identifier, converted into a [`String`].
    /// * `name` - Human-readable display name, converted into a [`String`].
    /// * `minecraft_version` - Minecraft release version such as `1.21.4`, converted into a [`String`].
    ///
    /// # Returns
    ///
    /// A validated [`VanillaInstance`], or an error if the resulting spec is invalid.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let instance = VanillaInstance::new("vanilla-1214", "Vanilla SMP", "1.21.4")?;
    /// ```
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
    ///
    /// # Arguments
    ///
    /// * `spec` - Instance specification to validate and wrap; must use [`Loader::Vanilla`].
    ///
    /// # Returns
    ///
    /// A validated [`VanillaInstance`] wrapping `spec`, or an error when the loader is not vanilla or validation fails.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let spec = InstanceSpec::vanilla("vanilla-1214", "Vanilla SMP", "1.21.4");
    /// let instance = VanillaInstance::from_spec(spec)?;
    /// ```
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
    ///
    /// # Arguments
    ///
    /// * `instance` - Domain instance from `less-core`; its loader must be [`Loader::Vanilla`].
    ///
    /// # Returns
    ///
    /// A [`VanillaInstance`] built from the core instance's id, name and version, or an error for non-vanilla loaders or invalid fields.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let instance = VanillaInstance::from_core(&core_instance)?;
    /// ```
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
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A shared reference to the wrapped [`InstanceSpec`].
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let spec = instance.spec();
    /// assert_eq!(spec.minecraft_version, "1.21.4");
    /// ```
    pub fn spec(&self) -> &InstanceSpec {
        &self.spec
    }

    /// Validates that a version JSON matches this instance's Minecraft version, then resolves it.
    ///
    /// Returns [`Error::InvalidInput`] when `details.id` differs from
    /// [`InstanceSpec::minecraft_version`].
    ///
    /// # Arguments
    ///
    /// * `details` - Parsed Minecraft version JSON whose `id` must match this instance's version.
    /// * `platform` - Target platform used to resolve libraries and platform-specific rules.
    ///
    /// # Returns
    ///
    /// The resolved Minecraft version, or an error when the version does not match or resolution fails.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let resolved = instance.resolve_details(&details, &Platform::windows())?;
    /// ```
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
    /// Returns the instance metadata through the loader-instance interface.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A shared reference to the wrapped [`InstanceSpec`].
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let spec = loader_instance.spec();
    /// ```
    fn spec(&self) -> &InstanceSpec {
        &self.spec
    }

    /// Validates matching version details and resolves them for this vanilla instance.
    ///
    /// # Arguments
    ///
    /// * `details` - Parsed Minecraft version JSON whose `id` must match the instance version.
    /// * `platform` - Target platform used when resolving the version.
    ///
    /// # Returns
    ///
    /// The resolved Minecraft version, or an error when the version mismatches or resolution fails.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let resolved = instance.resolve_from_details(&details, &Platform::windows())?;
    /// ```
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
        VersionDetails {
            id: id.into(),
            main_class: "net.minecraft.client.main.Main".into(),
            ..VersionDetails::default()
        }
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
            loader_version: None,
            provider: "fabric".into(),
            ram_gb: 8,
            playtime_hours: 118.2,
            last_played: String::new(),
            description: String::new(),
            jvm_args: String::new(),
            game_args: String::new(),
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
        assert_eq!(resolved.artifact_libraries().count(), 0);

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
            loader_version: None,
            provider: "vanilla".into(),
            ram_gb: 6,
            playtime_hours: 42.5,
            last_played: String::new(),
            description: String::new(),
            jvm_args: String::new(),
            game_args: String::new(),
        };
        let instance = VanillaInstance::from_core(&core_vanilla).unwrap();
        let paths = instance.default_paths("java".into(), std::path::Path::new(".minecraft"));
        assert_eq!(paths.game_dir, std::path::PathBuf::from(".minecraft/instances/vanilla-1214"));
        assert_eq!(paths.natives_dir, std::path::PathBuf::from(".minecraft/natives"));
    }
}
