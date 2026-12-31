//! Instance providers and their creation wizards.
//!
//! An [`InstanceProvider`] owns one instance-creation flow: it describes the wizard inputs the
//! launcher should collect, validates the answers and turns them into an [`InstanceSpec`].
//! Providers expose stable ids and argument ids only; user-facing labels, descriptions, help
//! texts and placeholders are localized by `less-i18n`.
//!
//! Providers can expose different argument sets and input kinds, so adding Fabric, NeoForge or
//! another source later only requires implementing this trait and registering it here.

use std::collections::HashMap;
use std::sync::LazyLock;

use less_error::{Error, Result};

use crate::fabric_provider::FabricInstanceProvider;
use crate::modded_providers::{ForgeInstanceProvider, NeoForgeInstanceProvider};
use crate::types::InstanceSpec;
use crate::vanilla_provider::VanillaMinecraftInstanceProvider;

/// Answers collected from a provider wizard, keyed by [`WizardArgument::id`].
pub type WizardValues = HashMap<String, String>;

/// One selectable option of a [`WizardArgumentKind::Select`] argument.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WizardOption {
    /// Stable value stored in [`WizardValues`].
    pub value: String,
    /// Human-readable option label supplied by the provider (for example a version number).
    pub label: String,
}

impl WizardOption {
    /// Creates a wizard option.
    ///
    /// # Arguments
    ///
    /// * `value` - Stable value stored in [`WizardValues`] when this option is selected.
    /// * `label` - Human-readable label shown for the option.
    ///
    /// # Returns
    ///
    /// A new [`WizardOption`] containing the converted value and label.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let option = WizardOption::new("1.21.4", "1.21.4");
    /// ```
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        WizardOption {
            value: value.into(),
            label: label.into(),
        }
    }
}

/// Input control rendered for a wizard argument.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WizardArgumentKind {
    /// Free-form single-line text input.
    Text,
    /// Selection from a fixed list of options.
    Select {
        /// Options the user can choose from.
        options: Vec<WizardOption>,
    },
}

/// One argument input in a provider's instance-creation wizard.
///
/// Display text for an argument is looked up by its stable [`id`](Self::id) in `less-i18n`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WizardArgument {
    /// Stable argument id used as the key in [`WizardValues`].
    pub id: &'static str,
    /// Whether the argument must have a non-empty value.
    pub required: bool,
    /// Initial value populated when the wizard opens.
    pub default_value: Option<String>,
    /// Input control used to edit this argument.
    pub kind: WizardArgumentKind,
}

impl WizardArgument {
    /// Creates a required text argument.
    ///
    /// # Arguments
    ///
    /// * `id` - Stable argument id used as the key in [`WizardValues`].
    ///
    /// # Returns
    ///
    /// A new required [`WizardArgument`] using a free-form text input.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let argument = WizardArgument::text("name");
    /// ```
    pub fn text(id: &'static str) -> Self {
        WizardArgument {
            id,
            required: true,
            default_value: None,
            kind: WizardArgumentKind::Text,
        }
    }

    /// Creates a required select argument.
    ///
    /// # Arguments
    ///
    /// * `id` - Stable argument id used as the key in [`WizardValues`].
    /// * `options` - Selectable options rendered for the argument.
    ///
    /// # Returns
    ///
    /// A new required [`WizardArgument`] using a select input over `options`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let argument = WizardArgument::select(
    ///     "minecraft_version",
    ///     vec![WizardOption::new("1.21.4", "1.21.4")],
    /// );
    /// ```
    pub fn select(id: &'static str, options: Vec<WizardOption>) -> Self {
        WizardArgument {
            id,
            required: true,
            default_value: None,
            kind: WizardArgumentKind::Select { options },
        }
    }

    /// Marks the argument as required or optional.
    ///
    /// # Arguments
    ///
    /// * `required` - Whether the argument must have a non-empty value.
    ///
    /// # Returns
    ///
    /// The updated [`WizardArgument`] with the new required flag.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let argument = WizardArgument::text("name").required(false);
    /// ```
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Sets the initial value populated when the wizard opens.
    ///
    /// # Arguments
    ///
    /// * `value` - Initial argument value stored as a string.
    ///
    /// # Returns
    ///
    /// The updated [`WizardArgument`] with the default value set.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let argument = WizardArgument::text("name").default_value("Survival");
    /// ```
    pub fn default_value(mut self, value: impl Into<String>) -> Self {
        self.default_value = Some(value.into());
        self
    }
}

/// Wizard metadata and arguments exposed by an [`InstanceProvider`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstanceWizard {
    /// Ordered argument inputs rendered by the launcher.
    pub arguments: Vec<WizardArgument>,
}

impl InstanceWizard {
    /// Creates a wizard for a provider.
    ///
    /// # Arguments
    ///
    /// * `arguments` - Ordered argument inputs rendered by the launcher.
    ///
    /// # Returns
    ///
    /// A new [`InstanceWizard`] containing the given arguments.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let wizard = InstanceWizard::new(vec![WizardArgument::text("name")]);
    /// ```
    pub fn new(arguments: Vec<WizardArgument>) -> Self {
        InstanceWizard { arguments }
    }

    /// Finds an argument by its stable id.
    ///
    /// # Arguments
    ///
    /// * `id` - Stable argument id to look up.
    ///
    /// # Returns
    ///
    /// A reference to the matching [`WizardArgument`], or `None` when no argument has that id.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let wizard = InstanceWizard::new(vec![WizardArgument::text("name")]);
    /// assert!(wizard.argument("name").is_some());
    /// ```
    pub fn argument(&self, id: &str) -> Option<&WizardArgument> {
        self.arguments.iter().find(|argument| argument.id == id)
    }

    /// Returns initial values for every argument that declares a default.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A [`WizardValues`] map containing only arguments with a default value.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let defaults = wizard.defaults();
    /// ```
    pub fn defaults(&self) -> WizardValues {
        self.arguments
            .iter()
            .filter_map(|argument| {
                argument
                    .default_value
                    .as_ref()
                    .map(|value| (argument.id.to_string(), value.clone()))
            })
            .collect()
    }
}

/// A launcher-facing source of game instances.
///
/// Each provider ships its own [`InstanceWizard`] with provider-specific argument inputs and
/// knows how to turn wizard answers into a validated [`InstanceSpec`]. Provider names,
/// descriptions and argument copy are localized by `less-i18n` using these stable ids.
pub trait InstanceProvider: Send + Sync {
    /// Stable provider identifier persisted with created instances.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The provider's stable identifier string.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let id = provider.id();
    /// ```
    fn id(&self) -> &'static str;

    /// Wizard definition, including the argument inputs for this provider.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// An [`InstanceWizard`] describing the provider's arguments.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let wizard = provider.wizard();
    /// ```
    fn wizard(&self) -> InstanceWizard;

    /// Validates wizard values and builds the instance spec for `instance_id`.
    ///
    /// # Arguments
    ///
    /// * `instance_id` - Stable id that the created instance will use.
    /// * `values` - Wizard answers collected from the user.
    ///
    /// # Returns
    ///
    /// The validated [`InstanceSpec`] on success, or an error when answers are invalid.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let spec = provider.create_spec("vanilla-1", &values)?;
    /// ```
    fn create_spec(&self, instance_id: &str, values: &WizardValues) -> Result<InstanceSpec>;

    /// Convenience alias for [`InstanceProvider::create_spec`].
    ///
    /// # Arguments
    ///
    /// * `instance_id` - Stable id that the created instance will use.
    /// * `values` - Wizard answers collected from the user.
    ///
    /// # Returns
    ///
    /// The validated [`InstanceSpec`] on success, or an error when answers are invalid.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let spec = provider.create_instance("vanilla-1", &values)?;
    /// ```
    fn create_instance(&self, instance_id: &str, values: &WizardValues) -> Result<InstanceSpec> {
        self.create_spec(instance_id, values)
    }
}

static PROVIDERS: LazyLock<Vec<&'static dyn InstanceProvider>> = LazyLock::new(|| {
    let vanilla: &'static dyn InstanceProvider =
        Box::leak(Box::new(VanillaMinecraftInstanceProvider::new()));
    let fabric: &'static dyn InstanceProvider =
        Box::leak(Box::new(FabricInstanceProvider::new()));
    let forge: &'static dyn InstanceProvider =
        Box::leak(Box::new(ForgeInstanceProvider::new()));
    let neoforge: &'static dyn InstanceProvider =
        Box::leak(Box::new(NeoForgeInstanceProvider::new()));
    vec![vanilla, fabric, forge, neoforge]
});

/// Returns every instance provider the launcher can offer right now.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// A static slice of all registered [`InstanceProvider`] implementations.
///
/// # Examples
///
/// ```rust,ignore
/// let providers = available_providers();
/// ```
pub fn available_providers() -> &'static [&'static dyn InstanceProvider] {
    PROVIDERS.as_slice()
}

/// Finds a registered instance provider by its stable id.
///
/// # Arguments
///
/// * `id` - Stable provider identifier such as `vanilla`, `fabric`, `forge` or `neoforge`.
///
/// # Returns
///
/// The matching provider, or `None` when no provider is registered with that id.
///
/// # Examples
///
/// ```rust,ignore
/// let provider = find_provider("vanilla");
/// ```
pub fn find_provider(id: &str) -> Option<&'static dyn InstanceProvider> {
    PROVIDERS
        .iter()
        .copied()
        .find(|provider| provider.id() == id)
}

/// Creates an [`InstanceSpec`] through a registered provider.
///
/// Returns [`Error::Unsupported`] when `provider_id` is not registered.
///
/// # Arguments
///
/// * `provider_id` - Stable id of the provider to create the instance with.
/// * `instance_id` - Stable id that the created instance will use.
/// * `values` - Wizard answers collected from the user.
///
/// # Returns
///
/// The validated [`InstanceSpec`] on success, or an error when the provider is unknown or answers
/// are invalid.
///
/// # Examples
///
/// ```rust,ignore
/// let spec = create_instance_spec("vanilla", "vanilla-1", &values)?;
/// ```
pub fn create_instance_spec(
    provider_id: &str,
    instance_id: &str,
    values: &WizardValues,
) -> Result<InstanceSpec> {
    let provider = find_provider(provider_id).ok_or_else(|| {
        Error::Unsupported(format!("instance provider {provider_id} is not supported yet"))
    })?;
    provider.create_spec(instance_id, values)
}

#[cfg(test)]
mod tests {
    use super::*;
    use less_core::Loader;

    #[test]
    fn registry_offers_all_four_providers() {
        let providers = available_providers();
        assert_eq!(providers.len(), 4);
        assert_eq!(providers[0].id(), "vanilla");
        assert_eq!(providers[1].id(), "fabric");
        assert_eq!(providers[2].id(), "forge");
        assert_eq!(providers[3].id(), "neoforge");
        for id in ["vanilla", "fabric", "forge", "neoforge"] {
            assert!(find_provider(id).is_some());
        }
    }

    #[test]
    fn wizard_defaults_only_include_arguments_with_defaults() {
        let wizard = find_provider("vanilla").unwrap().wizard();
        let defaults = wizard.defaults();
        assert_eq!(
            defaults.get("minecraft_version").map(String::as_str),
            Some("1.21.4")
        );
        assert!(!defaults.contains_key("name"));
    }

    #[test]
    fn create_instance_spec_uses_registered_provider_and_rejects_unknown() {
        let values = WizardValues::from([
            ("name".to_string(), "Survival".to_string()),
            ("minecraft_version".to_string(), "1.20.1".to_string()),
        ]);
        let spec = create_instance_spec("vanilla", "vanilla-1", &values).unwrap();
        assert_eq!(spec.loader, Loader::Vanilla);
        assert_eq!(spec.provider, "vanilla");
        assert_eq!(spec.minecraft_version, "1.20.1");

        let fabric = create_instance_spec("fabric", "fabric-1", &values).unwrap();
        assert_eq!(fabric.loader, Loader::Fabric);
        assert_eq!(fabric.provider, "fabric");
        let forge = create_instance_spec("forge", "forge-1", &values).unwrap();
        assert_eq!(forge.loader, Loader::Forge);
        let neoforge = create_instance_spec("neoforge", "neoforge-1", &values).unwrap();
        assert_eq!(neoforge.loader, Loader::NeoForge);
        assert!(matches!(
            create_instance_spec("quilt", "quilt-1", &values),
            Err(Error::Unsupported(_))
        ));
    }
}
