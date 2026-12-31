//! Shared wizard/spec helpers for Forge and NeoForge providers.

use less_core::Loader;
use less_error::{Error, Result};
use less_minecraft::fabric::validate_version_token;

use crate::provider::{InstanceWizard, WizardArgument, WizardOption, WizardValues};
use crate::types::InstanceSpec;
use crate::vanilla_provider::MINECRAFT_VERSIONS;

/// Normalizes provider Minecraft version lists with the built-in fallback.
pub struct VersionList;

impl VersionList {
    /// Normalizes a Minecraft version list with fallback defaults.
    ///
    /// # Arguments
    ///
    /// * `versions` - Iterator of raw version strings to trim and deduplicate.
    ///
    /// # Returns
    ///
    /// A deduplicated list in input order, or the built-in fallback versions when empty.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let versions = VersionList::collect(["1.21.4", " 1.20.1 "]);
    /// ```
    pub fn collect<I, S>(versions: I) -> Vec<String>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut list = Vec::new();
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
        list
    }
}

/// Builds the standard modded provider wizard with name, version and optional loader fields.
///
/// # Arguments
///
/// * `versions` - Non-empty ordered list of Minecraft versions offered by the wizard.
/// * `loader_arg` - Wizard argument key for the optional loader version field.
///
/// # Returns
///
/// An [`InstanceWizard`] containing name, Minecraft version and loader version arguments.
///
/// # Examples
///
/// ```rust,ignore
/// let wizard = modded_wizard(&versions, ARG_FABRIC_LOADER_VERSION);
/// ```
pub fn modded_wizard(versions: &[String], loader_arg: &'static str) -> InstanceWizard {
    let options = versions
        .iter()
        .map(|version| WizardOption::new(version.clone(), version.clone()))
        .collect();
    let version = WizardArgument::select("minecraft_version", options)
        .default_value(versions[0].clone());
    InstanceWizard::new(vec![
        WizardArgument::text("name"),
        version,
        WizardArgument::text(loader_arg)
            .required(false)
            .default_value(""),
    ])
}

/// Validates wizard values and builds a modded [`InstanceSpec`].
///
/// # Arguments
///
/// * `instance_id` - Identifier to assign to the new instance.
/// * `values` - Wizard field values submitted by the user.
/// * `versions` - Known Minecraft versions accepted by this provider.
/// * `loader` - Mod loader associated with the provider.
/// * `provider_id` - Stable instance provider identifier.
/// * `loader_arg` - Wizard argument key holding the optional loader version.
///
/// # Returns
///
/// A validated [`InstanceSpec`], or an error when fields are missing or unsupported.
///
/// # Examples
///
/// ```rust,ignore
/// let spec = modded_spec("id", &values, &versions, Loader::Forge, "forge", "forge_loader_version")?;
/// ```
pub fn modded_spec(
    instance_id: &str,
    values: &WizardValues,
    versions: &[String],
    loader: Loader,
    provider_id: &str,
    loader_arg: &str,
) -> Result<InstanceSpec> {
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
    if !versions.iter().any(|known| known == version) {
        return Err(Error::InvalidInput(format!(
            "unsupported Minecraft version: {version}"
        )));
    }
    let loader_version = values
        .get(loader_arg)
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    if let Some(loader_version) = &loader_version {
        validate_version_token(loader_version, "loader version")?;
    }
    let spec = InstanceSpec::new(instance_id, name, version, loader)
        .with_provider(provider_id)
        .with_loader_version(loader_version);
    spec.validate()?;
    Ok(spec)
}
