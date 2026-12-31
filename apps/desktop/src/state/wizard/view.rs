//! Derived wizard view models for the create-instance dialog.

use less_core::Loader;
use less_instance::{
    ARG_INSTANCE_NAME, ARG_MINECRAFT_VERSION, InstanceWizard, WizardArgumentKind,
};

use crate::state::LessState;

/// Field that owns the current inline validation error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WizardErrorField {
    Name,
    Version,
    General,
}

/// Visual state of the Minecraft version manifest fetch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WizardManifestStatus {
    Loading,
    Ready { count: usize },
    Offline { count: usize },
}

/// Values rendered by the wizard's live preview card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WizardPreview {
    pub provider_id: String,
    pub loader: Loader,
    pub name: String,
    pub version: String,
    pub ram_gb: u8,
}

/// Maps a provider id to its display loader kind.
///
/// # Arguments
///
/// * `provider_id` - Registered provider identifier string.
///
/// # Returns
///
/// The matching `Loader` variant, defaulting to vanilla for unknown ids.
///
/// # Examples
///
/// ```rust,ignore
/// assert_eq!(provider_loader("fabric"), Loader::Fabric);
/// ```
fn provider_loader(provider_id: &str) -> Loader {
    match provider_id {
        "fabric" => Loader::Fabric,
        "forge" => Loader::Forge,
        "neoforge" => Loader::NeoForge,
        _ => Loader::Vanilla,
    }
}

/// Counts selectable Minecraft version options in a wizard definition.
///
/// # Arguments
///
/// * `wizard` - Wizard definition whose version argument options are counted.
///
/// # Returns
///
/// The number of select options, or `0` for text or missing version arguments.
///
/// # Examples
///
/// ```rust,ignore
/// let count = version_option_count(&wizard);
/// ```
fn version_option_count(wizard: &InstanceWizard) -> usize {
    wizard
        .argument(ARG_MINECRAFT_VERSION)
        .map(|argument| match &argument.kind {
            WizardArgumentKind::Select { options } => options.len(),
            WizardArgumentKind::Text => 0,
        })
        .unwrap_or(0)
}

impl LessState {
    /// Derived data for the create-instance preview card.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A `WizardPreview` containing provider id, loader, name, version and default RAM.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let preview = state.wizard_preview();
    /// ```
    pub fn wizard_preview(&self) -> WizardPreview {
        let provider_id = if self.wizard_provider.is_empty() {
            less_instance::available_providers()
                .first()
                .map(|provider| provider.id().to_string())
                .unwrap_or_else(|| "vanilla".to_string())
        } else {
            self.wizard_provider.clone()
        };
        WizardPreview {
            loader: provider_loader(&provider_id),
            provider_id,
            name: self.wizard_value(ARG_INSTANCE_NAME).unwrap_or("").to_string(),
            version: self
                .wizard_value(ARG_MINECRAFT_VERSION)
                .unwrap_or("")
                .to_string(),
            ram_gb: self.default_ram_gb(),
        }
    }

    /// Visual manifest status; counts the versions available in the current wizard.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// `WizardManifestStatus::Loading`, `Offline` or `Ready` with the available version count.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let status = state.manifest_status();
    /// ```
    pub fn manifest_status(&self) -> WizardManifestStatus {
        let count = self
            .wizard_definition()
            .map(|wizard| version_option_count(&wizard))
            .unwrap_or(0);
        if self.wizard_manifest_job.is_some() {
            WizardManifestStatus::Loading
        } else if self.wizard_manifest_error.is_some() {
            WizardManifestStatus::Offline { count }
        } else {
            WizardManifestStatus::Ready { count }
        }
    }
}
