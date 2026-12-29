//! Wizard value editing and provider switching.

use less_instance::{ARG_INSTANCE_NAME, FABRIC_PROVIDER_ID, VANILLA_PROVIDER_ID};

use crate::state::LessState;

impl LessState {
    /// Resets the instance-creation wizard to `provider_id` and populates its default values.
    pub fn reset_wizard(&mut self, provider_id: &str) {
        self.wizard_provider = provider_id.to_string();
        self.wizard_values.clear();
        self.wizard_select_open = None;
        self.dialog_error = None;
        self.wizard_error_field = None;
        if let Some(wizard) = self.wizard_definition_for(provider_id) {
            for argument in wizard.arguments {
                let mut edit = rune::TextEdit::default();
                if (provider_id == VANILLA_PROVIDER_ID || provider_id == FABRIC_PROVIDER_ID)
                    && argument.id == ARG_INSTANCE_NAME
                {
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
        self.dialog_error = None;
        self.wizard_error_field = None;
    }

    /// Reads one wizard argument value as trimmed text.
    pub fn wizard_value(&self, arg_id: &str) -> Option<&str> {
        self.wizard_values.get(arg_id).map(|edit| edit.text.trim())
    }
}
