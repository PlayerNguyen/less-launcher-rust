//! Vanilla Minecraft instance provider and its creation wizard.

use less_error::{Error, Result};
use less_minecraft::{MinecraftApi, VersionManifest};
use rand::prelude::*;

use crate::provider::{
    InstanceProvider, InstanceWizard, WizardArgument, WizardOption, WizardValues,
};
use crate::types::InstanceSpec;

/// Stable provider id persisted with vanilla instances.
pub const VANILLA_PROVIDER_ID: &str = "vanilla";
/// Wizard argument id for the instance display name.
pub const ARG_INSTANCE_NAME: &str = "name";
/// Wizard argument id for the selected Minecraft version.
pub const ARG_MINECRAFT_VERSION: &str = "minecraft_version";
/// Built-in fallback releases used when the Mojang version manifest cannot be loaded.
///
/// When the manifest is available, its release versions (newest first) replace this list.
pub const MINECRAFT_VERSIONS: &[&str] = &[
    "1.21.4", "1.21.1", "1.20.6", "1.20.1", "1.19.4", "1.18.2", "1.16.5", "1.12.2", "1.8.9",
];
/// Default Minecraft version in the offline fallback list (the first entry of
/// [`MINECRAFT_VERSIONS`]).
pub const DEFAULT_MINECRAFT_VERSION: &str = MINECRAFT_VERSIONS[0];

/// Simple words combined to generate instance name suggestions.
pub const INSTANCE_NAME_ADJECTIVES: &[&str] = &[
    "Calm", "Bright", "Lucky", "Silent", "Sunny", "Misty", "Wild", "Cozy", "Swift", "Gentle",
    "Golden", "Frosty", "Amber", "Emerald", "Starry", "Mellow",
];
/// Simple nouns combined to generate instance name suggestions.
pub const INSTANCE_NAME_NOUNS: &[&str] = &[
    "Creeper", "Zombie", "Skeleton", "Enderman", "Warden", "Ghast", "Slime", "Villager",
    "Axolotl", "Panda", "Wolf", "Blaze", "Golem", "Guardian", "Dragon", "Shulker",
];

/// Generates a simple two-word instance name suggestion such as `Misty Creeper`.
///
/// Words are chosen from the built-in adjective and noun lists with `rand`'s thread-local
/// generator.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// A randomly chosen two-word name in the form `<adjective> <noun>`, such as `Misty Creeper`.
///
/// # Examples
///
/// ```rust,ignore
/// let suggestion = random_instance_name();
/// assert_eq!(suggestion.split(' ').count(), 2);
/// ```
pub fn random_instance_name() -> String {
    let mut rng = rand::rng();
    let adjective = INSTANCE_NAME_ADJECTIVES
        .choose(&mut rng)
        .expect("adjective list is not empty");
    let noun = INSTANCE_NAME_NOUNS
        .choose(&mut rng)
        .expect("noun list is not empty");
    format!("{adjective} {noun}")
}

/// Instance provider for unmodded, vanilla Minecraft releases.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VanillaMinecraftInstanceProvider {
    versions: Vec<String>,
}

impl Default for VanillaMinecraftInstanceProvider {
    /// Creates a vanilla provider with the built-in fallback release list.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A new [`VanillaMinecraftInstanceProvider`] equivalent to [`Self::new`].
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let provider = VanillaMinecraftInstanceProvider::default();
    /// ```
    fn default() -> Self {
        Self::new()
    }
}

impl VanillaMinecraftInstanceProvider {
    /// Stable provider id.
    pub const ID: &'static str = VANILLA_PROVIDER_ID;

    /// Creates the vanilla provider backed by the built-in fallback release list.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A new [`VanillaMinecraftInstanceProvider`] using [`MINECRAFT_VERSIONS`] as its versions.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let provider = VanillaMinecraftInstanceProvider::new();
    /// assert_eq!(provider.default_version(), Some("1.21.4"));
    /// ```
    pub fn new() -> Self {
        VanillaMinecraftInstanceProvider {
            versions: MINECRAFT_VERSIONS
                .iter()
                .map(|version| (*version).to_string())
                .collect(),
        }
    }

    /// Creates the vanilla provider from an ordered list of Minecraft versions (newest first).
    ///
    /// Empty and duplicate entries are ignored; when no usable version remains the built-in
    /// fallback list is used.
    ///
    /// # Arguments
    ///
    /// * `versions` - Iterable of version strings ordered newest first; entries are trimmed, and empty or duplicate versions are skipped.
    ///
    /// # Returns
    ///
    /// A [`VanillaMinecraftInstanceProvider`] with the cleaned versions, or one backed by the fallback list when none remain.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let provider = VanillaMinecraftInstanceProvider::with_versions(["1.22.0", "1.21.4"]);
    /// ```
    pub fn with_versions<I, S>(versions: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut versions_out: Vec<String> = Vec::new();
        for raw in versions {
            let raw = raw.into();
            let version = raw.trim();
            if !version.is_empty() && !versions_out.iter().any(|existing| existing == version) {
                versions_out.push(version.to_string());
            }
        }
        if versions_out.is_empty() {
            Self::new()
        } else {
            VanillaMinecraftInstanceProvider {
                versions: versions_out,
            }
        }
    }

    /// Ordered Minecraft versions offered by this provider's wizard.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A slice of version strings ordered newest first.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let versions = provider.versions();
    /// ```
    pub fn versions(&self) -> &[String] {
        &self.versions
    }

    /// Builds wizard options from this provider's versions.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A vector of [`WizardOption`] values whose labels and values are the provider's versions.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let options = provider.version_options();
    /// ```
    pub fn version_options(&self) -> Vec<WizardOption> {
        self.versions
            .iter()
            .map(|version| WizardOption::new(version.clone(), version.clone()))
            .collect()
    }

    /// Default selected version, i.e. the newest release available to this provider.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The first configured version as a string slice, or `None` when no versions are configured.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let default = provider.default_version();
    /// ```
    pub fn default_version(&self) -> Option<&str> {
        self.versions.first().map(String::as_str)
    }

    /// Extracts release version ids from a parsed Mojang version manifest, newest first.
    ///
    /// # Arguments
    ///
    /// * `manifest` - Parsed Mojang version manifest containing version entries with a `kind` field.
    ///
    /// # Returns
    ///
    /// A vector of version ids whose `kind` is `"release"`, preserving manifest order.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let releases = VanillaMinecraftInstanceProvider::release_versions_from_manifest(&manifest);
    /// ```
    pub fn release_versions_from_manifest(manifest: &VersionManifest) -> Vec<String> {
        manifest
            .versions
            .iter()
            .filter(|entry| entry.kind == "release")
            .map(|entry| entry.id.clone())
            .collect()
    }

    /// Fetches the Mojang version manifest and returns its release versions, newest first.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A vector of release version ids, or a network/not-found error when the manifest cannot be fetched or has no releases.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let releases = VanillaMinecraftInstanceProvider::fetch_release_versions()?;
    /// ```
    pub fn fetch_release_versions() -> Result<Vec<String>> {
        let manifest = MinecraftApi::new().fetch_manifest()?;
        Self::releases_or_error(&manifest)
    }

    /// Fetches release versions from a custom manifest URL (mirror or test server).
    ///
    /// # Arguments
    ///
    /// * `url` - Manifest URL to fetch, converted into a [`String`].
    ///
    /// # Returns
    ///
    /// A vector of release version ids, or a network/not-found error when the manifest cannot be fetched or has no releases.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let releases = VanillaMinecraftInstanceProvider::fetch_release_versions_from_url(
    ///     "https://example.invalid/version_manifest_v2.json",
    /// )?;
    /// ```
    pub fn fetch_release_versions_from_url(url: impl Into<String>) -> Result<Vec<String>> {
        let manifest = MinecraftApi::with_manifest_url(url).fetch_manifest()?;
        Self::releases_or_error(&manifest)
    }

    /// Extracts release versions from a manifest, failing when none are present.
    ///
    /// # Arguments
    ///
    /// * `manifest` - Parsed Mojang version manifest to inspect.
    ///
    /// # Returns
    ///
    /// A vector of release version ids, or [`Error::NotFound`] when the manifest has no release entries.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let releases = VanillaMinecraftInstanceProvider::releases_or_error(&manifest)?;
    /// ```
    fn releases_or_error(manifest: &VersionManifest) -> Result<Vec<String>> {
        let versions = Self::release_versions_from_manifest(manifest);
        if versions.is_empty() {
            Err(Error::NotFound(
                "Minecraft release versions in version manifest".to_string(),
            ))
        } else {
            Ok(versions)
        }
    }
}

impl InstanceProvider for VanillaMinecraftInstanceProvider {
    /// Returns the stable vanilla provider identifier.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The static provider id string `"vanilla"`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// assert_eq!(provider.id(), "vanilla");
    /// ```
    fn id(&self) -> &'static str {
        Self::ID
    }

    /// Builds the vanilla creation wizard with name and version inputs.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// An [`InstanceWizard`] containing a text name argument and a version select defaulting to the newest version.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let wizard = provider.wizard();
    /// ```
    fn wizard(&self) -> InstanceWizard {
        let mut version_arg =
            WizardArgument::select(ARG_MINECRAFT_VERSION, self.version_options());
        if let Some(default) = self.default_version() {
            version_arg = version_arg.default_value(default.to_string());
        }
        InstanceWizard::new(vec![
            WizardArgument::text(ARG_INSTANCE_NAME),
            version_arg,
        ])
    }

    /// Creates and validates a vanilla instance spec from submitted wizard values.
    ///
    /// # Arguments
    ///
    /// * `instance_id` - Identifier assigned to the new instance.
    /// * `values` - Submitted wizard values containing non-empty name and a supported Minecraft version.
    ///
    /// # Returns
    ///
    /// A validated [`InstanceSpec`] with the vanilla loader and this provider's id, or an error for missing, unsupported or invalid fields.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let values = WizardValues::from([
    ///     ("name".to_string(), "Skyblock".to_string()),
    ///     ("minecraft_version".to_string(), "1.20.1".to_string()),
    /// ]);
    /// let spec = provider.create_spec("vanilla-1", &values)?;
    /// ```
    fn create_spec(&self, instance_id: &str, values: &WizardValues) -> Result<InstanceSpec> {
        let name = values
            .get(ARG_INSTANCE_NAME)
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
            .ok_or_else(|| Error::MissingField("instance name".to_string()))?;
        let version = values
            .get(ARG_MINECRAFT_VERSION)
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
            .ok_or_else(|| Error::MissingField("minecraft version".to_string()))?;
        if !self.versions.iter().any(|known| known == version) {
            return Err(Error::InvalidInput(format!(
                "unsupported Minecraft version: {version}"
            )));
        }
        let spec = InstanceSpec::vanilla(instance_id, name, version).with_provider(Self::ID);
        spec.validate()?;
        Ok(spec)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::WizardArgumentKind;
    use less_core::Loader;
    use less_minecraft::{LatestVersions, VersionEntry};

    fn manifest_entry(id: &str, kind: &str) -> VersionEntry {
        VersionEntry {
            id: id.into(),
            kind: kind.into(),
            url: format!("https://example.invalid/{id}"),
            time: None,
            release_time: None,
            sha1: None,
            compliance_level: None,
        }
    }

    #[test]
    fn wizard_exposes_name_and_minecraft_version_select_argument() {
        let provider = VanillaMinecraftInstanceProvider::new();
        assert_eq!(provider.id(), "vanilla");
        let wizard = provider.wizard();
        assert_eq!(wizard.arguments.len(), 2);

        let name = wizard.argument(ARG_INSTANCE_NAME).unwrap();
        assert!(name.required);
        assert!(matches!(name.kind, WizardArgumentKind::Text));

        let version = wizard.argument(ARG_MINECRAFT_VERSION).unwrap();
        assert!(version.required);
        assert_eq!(
            version.default_value.as_deref(),
            Some(DEFAULT_MINECRAFT_VERSION)
        );
        match &version.kind {
            WizardArgumentKind::Select { options } => {
                assert!(options.iter().any(|option| option.value == "1.21.4"));
                assert!(options.iter().any(|option| option.value == "1.20.1"));
                assert_eq!(options.len(), MINECRAFT_VERSIONS.len());
            }
            other => panic!("expected select input, got {other:?}"),
        }
    }

    #[test]
    fn manifest_release_versions_drive_wizard_options_and_default() {
        let manifest = VersionManifest {
            latest: LatestVersions {
                release: "1.22.0".into(),
                snapshot: "26w01a".into(),
            },
            versions: vec![
                manifest_entry("26w01a", "snapshot"),
                manifest_entry("1.22.0", "release"),
                manifest_entry("1.21.4", "release"),
                manifest_entry("b1.7.3", "old_beta"),
            ],
        };
        let versions = VanillaMinecraftInstanceProvider::release_versions_from_manifest(&manifest);
        assert_eq!(versions, vec!["1.22.0", "1.21.4"]);

        let provider = VanillaMinecraftInstanceProvider::with_versions(versions);
        let wizard = provider.wizard();
        let version = wizard.argument(ARG_MINECRAFT_VERSION).unwrap();
        assert_eq!(version.default_value.as_deref(), Some("1.22.0"));
        match &version.kind {
            WizardArgumentKind::Select { options } => {
                let values: Vec<&str> = options.iter().map(|option| option.value.as_str()).collect();
                assert_eq!(values, vec!["1.22.0", "1.21.4"]);
            }
            other => panic!("expected select input, got {other:?}"),
        }
    }

    #[test]
    fn random_instance_names_use_simple_words() {
        let names: Vec<String> = (0..6).map(|_| random_instance_name()).collect();
        for name in &names {
            let words: Vec<&str> = name.split(' ').collect();
            assert_eq!(words.len(), 2, "unexpected name shape: {name}");
            assert!(INSTANCE_NAME_ADJECTIVES.contains(&words[0]));
            assert!(INSTANCE_NAME_NOUNS.contains(&words[1]));
        }
        assert!(
            names.iter().any(|name| name != &names[0]),
            "successive suggestions should vary"
        );
    }

    #[test]
    fn creates_validated_vanilla_spec_and_rejects_bad_arguments() {
        let provider = VanillaMinecraftInstanceProvider::new();
        let values = WizardValues::from([
            ("name".to_string(), "  Skyblock  ".to_string()),
            ("minecraft_version".to_string(), "1.20.1".to_string()),
        ]);
        let spec = provider.create_spec("vanilla-1", &values).unwrap();
        assert_eq!(spec.id, "vanilla-1");
        assert_eq!(spec.name, "Skyblock");
        assert_eq!(spec.minecraft_version, "1.20.1");
        assert_eq!(spec.loader, Loader::Vanilla);
        assert_eq!(spec.provider, VANILLA_PROVIDER_ID);

        let missing_name = WizardValues::from([(
            "minecraft_version".to_string(),
            "1.21.4".to_string(),
        )]);
        assert!(matches!(
            provider.create_spec("vanilla-2", &missing_name),
            Err(Error::MissingField(field)) if field == "instance name"
        ));

        let missing_version = WizardValues::from([("name".to_string(), "No version".to_string())]);
        assert!(matches!(
            provider.create_spec("vanilla-3", &missing_version),
            Err(Error::MissingField(field)) if field == "minecraft version"
        ));

        let unknown_version = WizardValues::from([
            ("name".to_string(), "Future".to_string()),
            ("minecraft_version".to_string(), "9.9.9".to_string()),
        ]);
        assert!(matches!(
            provider.create_spec("vanilla-4", &unknown_version),
            Err(Error::InvalidInput(_))
        ));

        let manifest_provider =
            VanillaMinecraftInstanceProvider::with_versions(["1.22.0", "1.21.4"]);
        let manifest_values = WizardValues::from([
            ("name".to_string(), "Manifest".to_string()),
            ("minecraft_version".to_string(), "1.22.0".to_string()),
        ]);
        assert_eq!(
            manifest_provider
                .create_spec("vanilla-5", &manifest_values)
                .unwrap()
                .minecraft_version,
            "1.22.0"
        );
        assert!(matches!(
            manifest_provider.create_spec("vanilla-6", &values),
            Err(Error::InvalidInput(_))
        ));
    }
}
