//! Instance creation submission.

use less_core::{Instance, LogLevel};
use less_i18n::{self as i18n, Key};
use less_instance::{
    FABRIC_PROVIDER_ID, FORGE_PROVIDER_ID, InstanceProvider, NEOFORGE_PROVIDER_ID,
    VANILLA_PROVIDER_ID, WizardValues,
};
use rune::Tx;

use crate::state::{LessState, ToastKind, WizardErrorField};

impl LessState {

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

    fn instance_creation_error(&self, error: &less_error::Error) -> (String, WizardErrorField) {
        match error {
            less_error::Error::MissingField(field) if field == "instance name" => (
                i18n::tr(self.lang, Key::ErrInstanceNameEmpty).to_string(),
                WizardErrorField::Name,
            ),
            less_error::Error::MissingField(field) if field == "minecraft version" => (
                i18n::tr(self.lang, Key::ErrInstanceVersionRequired).to_string(),
                WizardErrorField::Version,
            ),
            less_error::Error::MissingField(field) => (
                i18n::tf(
                    self.lang,
                    Key::ErrInstanceWizardArgument,
                    &[("field", field)],
                ),
                WizardErrorField::General,
            ),
            less_error::Error::InvalidInput(_) => (
                i18n::tr(self.lang, Key::ErrInstanceVersionUnsupported).to_string(),
                WizardErrorField::Version,
            ),
            less_error::Error::Unsupported(_) => (
                i18n::tr(self.lang, Key::ErrInstanceProviderUnsupported).to_string(),
                WizardErrorField::General,
            ),
            other => (other.to_string(), WizardErrorField::General),
        }
    }

    pub fn submit_create_instance(&mut self, tx: &mut Tx) {
        let Some(wizard) = self.wizard_definition() else {
            self.dialog_error =
                Some(i18n::tr(self.lang, Key::ErrInstanceProviderUnsupported).to_string());
            self.wizard_error_field = Some(WizardErrorField::General);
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
        } else if provider_id == FABRIC_PROVIDER_ID {
            self.fabric_provider().create_spec(&id, &values)
        } else if provider_id == FORGE_PROVIDER_ID {
            self.forge_provider().create_spec(&id, &values)
        } else if provider_id == NEOFORGE_PROVIDER_ID {
            self.neoforge_provider().create_spec(&id, &values)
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
                let (message, field) = self.instance_creation_error(&error);
                self.dialog_error = Some(message);
                self.wizard_error_field = Some(field);
                return;
            }
        };
        let instance = Instance {
            id: spec.id.clone(),
            name: spec.name.clone(),
            version: spec.minecraft_version.clone(),
            loader: spec.loader,
            loader_version: spec.loader_version.clone(),
            provider: spec.provider.clone(),
            ram_gb: self.default_ram_gb(),
            playtime_hours: 0.0,
            last_played: i18n::tr(self.lang, Key::InstanceNeverPlayed).into(),
            description: i18n::tr(self.lang, Key::InstanceNewDescription).into(),
            jvm_args: String::new(),
            game_args: String::new(),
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
