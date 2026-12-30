//! Minecraft version manifest fetching and provider definitions.

use std::sync::{Arc, Mutex};

use less_instance::{
    ARG_INSTANCE_NAME, FABRIC_PROVIDER_ID, FORGE_PROVIDER_ID, FabricInstanceProvider,
    ForgeInstanceProvider, InstanceProvider, InstanceWizard, NEOFORGE_PROVIDER_ID,
    NeoForgeInstanceProvider, VANILLA_PROVIDER_ID, VanillaMinecraftInstanceProvider,
};

use crate::state::{Dialog, LessState, ManifestJob};

impl LessState {

    pub(crate) fn vanilla_provider(&self) -> VanillaMinecraftInstanceProvider {
        match &self.wizard_versions {
            Some(versions) if !versions.is_empty() => {
                VanillaMinecraftInstanceProvider::with_versions(versions.clone())
            }
            _ => VanillaMinecraftInstanceProvider::new(),
        }
    }

    pub(crate) fn fabric_provider(&self) -> FabricInstanceProvider {
        match &self.wizard_versions {
            Some(versions) if !versions.is_empty() => {
                FabricInstanceProvider::with_versions(versions.clone())
            }
            _ => FabricInstanceProvider::new(),
        }
    }

    pub(crate) fn forge_provider(&self) -> ForgeInstanceProvider {
        match &self.wizard_versions {
            Some(versions) if !versions.is_empty() => {
                ForgeInstanceProvider::with_versions(versions.clone())
            }
            _ => ForgeInstanceProvider::new(),
        }
    }

    pub(crate) fn neoforge_provider(&self) -> NeoForgeInstanceProvider {
        match &self.wizard_versions {
            Some(versions) if !versions.is_empty() => {
                NeoForgeInstanceProvider::with_versions(versions.clone())
            }
            _ => NeoForgeInstanceProvider::new(),
        }
    }

    pub(crate) fn wizard_definition_for(&self, provider_id: &str) -> Option<InstanceWizard> {
        if provider_id == VANILLA_PROVIDER_ID {
            Some(self.vanilla_provider().wizard())
        } else if provider_id == FABRIC_PROVIDER_ID {
            Some(self.fabric_provider().wizard())
        } else if provider_id == FORGE_PROVIDER_ID {
            Some(self.forge_provider().wizard())
        } else if provider_id == NEOFORGE_PROVIDER_ID {
            Some(self.neoforge_provider().wizard())
        } else {
            less_instance::find_provider(provider_id).map(|provider| provider.wizard())
        }
    }

    /// Returns the wizard definition for the selected provider, with manifest versions applied
    /// to the vanilla Minecraft version argument when they are available.
    pub fn wizard_definition(&self) -> Option<InstanceWizard> {
        self.wizard_definition_for(&self.wizard_provider)
    }

    /// Starts fetching Minecraft release versions from Mojang's version manifest in a background
    /// thread. Results are applied on the next [`super::poll`].
    pub fn start_manifest_fetch(&mut self) {
        if self.wizard_manifest_job.is_some() || self.wizard_versions.is_some() {
            return;
        }
        let slot: Arc<Mutex<Option<std::result::Result<Vec<String>, String>>>> =
            Arc::new(Mutex::new(None));
        let worker_slot = slot.clone();
        std::thread::spawn(move || {
            let result = VanillaMinecraftInstanceProvider::fetch_release_versions()
                .map_err(|error| error.to_string());
            if let Ok(mut guard) = worker_slot.lock() {
                *guard = Some(result);
            }
        });
        self.wizard_manifest_job = Some(ManifestJob { result: slot });
        self.wizard_manifest_error = None;
    }

    /// Applies manifest release versions (newest first) and refreshes the open wizard while
    /// preserving the typed instance name. The version selection resets to the manifest's newest
    /// release.
    pub fn apply_manifest_versions(&mut self, versions: Vec<String>) {
        if versions.is_empty() {
            return;
        }
        let current_name = self
            .wizard_values
            .get(ARG_INSTANCE_NAME)
            .map(|edit| edit.text.clone());
        self.wizard_versions = Some(versions);
        self.wizard_manifest_error = None;
        if self.dialog == Dialog::CreateInstance && self.wizard_provider == VANILLA_PROVIDER_ID {
            self.reset_wizard(VANILLA_PROVIDER_ID);
            if let Some(name) = current_name {
                self.set_wizard_value(ARG_INSTANCE_NAME, &name);
            }
        }
    }

    pub(crate) fn poll_manifest_fetch(&mut self) -> bool {
        let Some(job) = &self.wizard_manifest_job else {
            return false;
        };
        let Some(result) = crate::state::take_worker_result(&job.result) else {
            return false;
        };
        self.wizard_manifest_job = None;
        match result {
            Ok(versions) if !versions.is_empty() => self.apply_manifest_versions(versions),
            Ok(_) => {
                self.wizard_manifest_error =
                    Some("version manifest contained no release versions".into());
            }
            Err(error) => self.wizard_manifest_error = Some(error),
        }
        true
    }

}
