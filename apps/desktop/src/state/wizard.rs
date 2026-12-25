//! Dialogs, instance creation wizard and manifest fetching.

use std::sync::{Arc, Mutex};

use less_core::{AccountKind, DEFAULT_RAM_GB, Instance, LogLevel};
use less_i18n::{self as i18n, Key};
use less_instance::{
    ARG_INSTANCE_NAME, InstanceProvider, InstanceWizard, VANILLA_PROVIDER_ID,
    VanillaMinecraftInstanceProvider, WizardValues,
};
use rune::Tx;

use super::{Dialog, LessState, ManifestJob, ToastKind};

impl LessState {
    pub fn open_dialog(&mut self, dialog: Dialog) {
        self.dialog = dialog;
        self.dialog_error = None;
        match dialog {
            Dialog::CreateInstance => {
                let provider_id = less_instance::available_providers()
                    .first()
                    .map(|provider| provider.id())
                    .unwrap_or(VANILLA_PROVIDER_ID);
                self.reset_wizard(provider_id);
                if self.auto_fetch_manifest
                    && self.wizard_versions.is_none()
                    && self.wizard_manifest_job.is_none()
                {
                    self.start_manifest_fetch();
                }
            }
            Dialog::AddAccount => {
                self.draft_username.replace_text("");
                self.draft_account_kind = AccountKind::Offline;
            }
            Dialog::None => {}
        }
    }

    pub fn close_dialog(&mut self) {
        self.dialog = Dialog::None;
        self.dialog_error = None;
        self.wizard_select_open = None;
    }

    fn vanilla_provider(&self) -> VanillaMinecraftInstanceProvider {
        match &self.wizard_versions {
            Some(versions) if !versions.is_empty() => {
                VanillaMinecraftInstanceProvider::with_versions(versions.clone())
            }
            _ => VanillaMinecraftInstanceProvider::new(),
        }
    }

    fn wizard_definition_for(&self, provider_id: &str) -> Option<InstanceWizard> {
        if provider_id == VANILLA_PROVIDER_ID {
            Some(self.vanilla_provider().wizard())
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

    pub(super) fn poll_manifest_fetch(&mut self) -> bool {
        let Some(job) = &self.wizard_manifest_job else {
            return false;
        };
        let Some(result) = super::take_worker_result(&job.result) else {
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

    /// Resets the instance-creation wizard to `provider_id` and populates its default values.
    pub fn reset_wizard(&mut self, provider_id: &str) {
        self.wizard_provider = provider_id.to_string();
        self.wizard_values.clear();
        self.wizard_select_open = None;
        self.dialog_error = None;
        if let Some(wizard) = self.wizard_definition_for(provider_id) {
            for argument in wizard.arguments {
                let mut edit = rune::TextEdit::default();
                if provider_id == VANILLA_PROVIDER_ID && argument.id == ARG_INSTANCE_NAME {
                    edit.replace_text(&less_instance::random_instance_name());
                } else if let Some(default) = argument.default_value {
                    edit.replace_text(&default);
                }
                self.wizard_values.insert(argument.id.to_string(), edit);
            }
        }
    }

    /// Replaces the wizard's instance name with a new simple random suggestion.
    pub fn randomize_wizard_name(&mut self) {
        self.set_wizard_value(ARG_INSTANCE_NAME, &less_instance::random_instance_name());
    }

    /// Switches the instance-creation wizard to another registered provider.
    pub fn select_wizard_provider(&mut self, provider_id: &str) {
        self.reset_wizard(provider_id);
    }

    /// Sets one wizard argument value (used by tests and select-style wizard inputs).
    pub fn set_wizard_value(&mut self, arg_id: &str, value: &str) {
        self.wizard_values
            .entry(arg_id.to_string())
            .or_default()
            .replace_text(value);
    }

    /// Reads one wizard argument value as trimmed text.
    pub fn wizard_value(&self, arg_id: &str) -> Option<&str> {
        self.wizard_values.get(arg_id).map(|edit| edit.text.trim())
    }

    pub fn cycle_draft_account_kind(&mut self) {
        self.draft_account_kind = match self.draft_account_kind {
            AccountKind::Offline => AccountKind::Microsoft,
            AccountKind::Microsoft => AccountKind::Offline,
        };
    }

    fn next_wizard_instance_id(&mut self, provider_id: &str) -> String {
        let mut seq = self.next_instance_seq.max(1);
        loop {
            let candidate = format!("{provider_id}-{seq}");
            seq += 1;
            if !self
                .instances
                .iter()
                .any(|instance| instance.id == candidate)
            {
                self.next_instance_seq = seq;
                return candidate;
            }
        }
    }

    fn instance_creation_error(&self, error: &less_error::Error) -> String {
        match error {
            less_error::Error::MissingField(field) if field == "instance name" => {
                i18n::tr(self.lang, Key::ErrInstanceNameEmpty).to_string()
            }
            less_error::Error::MissingField(field) if field == "minecraft version" => {
                i18n::tr(self.lang, Key::ErrInstanceVersionRequired).to_string()
            }
            less_error::Error::MissingField(field) => i18n::tf(
                self.lang,
                Key::ErrInstanceWizardArgument,
                &[("field", field)],
            ),
            less_error::Error::InvalidInput(_) => {
                i18n::tr(self.lang, Key::ErrInstanceVersionUnsupported).to_string()
            }
            less_error::Error::Unsupported(_) => {
                i18n::tr(self.lang, Key::ErrInstanceProviderUnsupported).to_string()
            }
            other => other.to_string(),
        }
    }

    pub fn submit_create_instance(&mut self, tx: &mut Tx) {
        let Some(wizard) = self.wizard_definition() else {
            self.dialog_error =
                Some(i18n::tr(self.lang, Key::ErrInstanceProviderUnsupported).to_string());
            return;
        };
        let provider_id = self.wizard_provider.clone();
        let mut values = WizardValues::new();
        for argument in &wizard.arguments {
            let value = self
                .wizard_values
                .get(argument.id)
                .map(|edit| edit.text.trim().to_string())
                .unwrap_or_default();
            values.insert(argument.id.to_string(), value);
        }
        let id = self.next_wizard_instance_id(&provider_id);
        let spec_result = if provider_id == VANILLA_PROVIDER_ID {
            self.vanilla_provider().create_spec(&id, &values)
        } else if let Some(provider) = less_instance::find_provider(&provider_id) {
            provider.create_spec(&id, &values)
        } else {
            Err(less_error::Error::Unsupported(format!(
                "instance provider {provider_id} is not supported yet"
            )))
        };
        let spec = match spec_result {
            Ok(spec) => spec,
            Err(error) => {
                self.dialog_error = Some(self.instance_creation_error(&error));
                return;
            }
        };
        let instance = Instance {
            id: spec.id.clone(),
            name: spec.name.clone(),
            version: spec.minecraft_version.clone(),
            loader: spec.loader,
            provider: spec.provider.clone(),
            ram_gb: DEFAULT_RAM_GB,
            playtime_hours: 0.0,
            last_played: i18n::tr(self.lang, Key::InstanceNeverPlayed).into(),
            description: i18n::tr(self.lang, Key::InstanceNewDescription).into(),
        };
        let loader = instance.loader;
        let name = instance.name.clone();
        let version = instance.version.clone();
        let provider_id = instance.provider.clone();
        self.instances.push(instance);
        self.selected_instance = id;
        self.sync_active_instances();
        self.close_dialog();
        self.persist_profiles();
        self.add_log(
            LogLevel::Info,
            format!(
                "[Launcher] Created instance {name} (Minecraft {version}, {loader}, provider {provider_id})"
            ),
        );
        self.toast(
            i18n::tf(self.lang, Key::ToastInstanceCreated, &[("name", &name)]),
            ToastKind::Success,
        );
        self.arm_timers(tx);
    }
}
