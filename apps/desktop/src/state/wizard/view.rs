//! Derived wizard view models for the create-instance dialog.

use std::path::PathBuf;

use less_core::{DEFAULT_RAM_GB, Loader};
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

fn provider_loader(provider_id: &str) -> Loader {
    match provider_id {
        "fabric" => Loader::Fabric,
        "forge" => Loader::Forge,
        "neoforge" => Loader::NeoForge,
        _ => Loader::Vanilla,
    }
}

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
            ram_gb: DEFAULT_RAM_GB,
        }
    }

    /// Visual manifest status; counts the versions available in the current wizard.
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

    /// Read-only instances directory shown in the real app; hidden in demo/test states.
    pub fn wizard_instances_dir(&self) -> Option<PathBuf> {
        self.profile_store.as_ref()?;
        less_core::app_data_dir()
            .ok()
            .map(|root| root.join("instances"))
    }
}
