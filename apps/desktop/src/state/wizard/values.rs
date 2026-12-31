//! Wizard value editing and provider switching.

use less_instance::ARG_INSTANCE_NAME;

use crate::state::LessState;

impl LessState {
    /// Resets the instance-creation wizard to `provider_id` and populates its default values.
    ///
    /// # Arguments
    ///
    /// * `provider_id` - Identifier of the provider to select for the wizard.
    ///
    /// # Returns
    ///
    /// Nothing is returned; wizard values, errors and select state are reset in place.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.reset_wizard("fabric");
    /// ```
    pub fn reset_wizard(&mut self, provider_id: &str) {
        self.wizard_provider = provider_id.to_string();
        self.wizard_values.clear();
        self.wizard_select_open = None;
        self.dialog_error = None;
        self.wizard_error_field = None;
        if let Some(wizard) = self.wizard_definition_for(provider_id) {
            for argument in wizard.arguments {
                let mut edit = rune::TextEdit::default();
                if argument.id == ARG_INSTANCE_NAME {
                    edit.replace_text(&less_instance::random_instance_name());
                } else if let Some(default) = argument.default_value {
                    edit.replace_text(&default);
                }
                self.wizard_values.insert(argument.id.to_string(), edit);
            }
        }
    }

    /// Replaces the wizard's instance name with a new simple random suggestion.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the instance name wizard value is updated.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.randomize_wizard_name();
    /// ```
    pub fn randomize_wizard_name(&mut self) {
        self.set_wizard_value(ARG_INSTANCE_NAME, &less_instance::random_instance_name());
    }

    /// Switches the instance-creation wizard to another registered provider.
    ///
    /// # Arguments
    ///
    /// * `provider_id` - Identifier of the provider to switch to.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the wizard is reset to the new provider.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.select_wizard_provider("forge");
    /// ```
    pub fn select_wizard_provider(&mut self, provider_id: &str) {
        self.reset_wizard(provider_id);
    }

    /// Sets one wizard argument value (used by tests and select-style wizard inputs).
    ///
    /// # Arguments
    ///
    /// * `arg_id` - Wizard argument identifier such as `name` or `mc_version`.
    /// * `value` - Text value to replace the argument's current text with.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the argument value is updated and validation errors are cleared.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.set_wizard_value("name", "My World");
    /// ```
    pub fn set_wizard_value(&mut self, arg_id: &str, value: &str) {
        self.wizard_values
            .entry(arg_id.to_string())
            .or_default()
            .replace_text(value);
        self.dialog_error = None;
        self.wizard_error_field = None;
    }

    /// Reads one wizard argument value as trimmed text.
    ///
    /// # Arguments
    ///
    /// * `arg_id` - Wizard argument identifier to look up.
    ///
    /// # Returns
    ///
    /// `Some` trimmed argument text, or `None` when the argument is not present.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let name = state.wizard_value("name").unwrap_or("");
    /// ```
    pub fn wizard_value(&self, arg_id: &str) -> Option<&str> {
        self.wizard_values.get(arg_id).map(|edit| edit.text.trim())
    }
}
