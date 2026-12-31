//! Validation and persistence for the edit-instance dialog.

use less_core::LogLevel;
use less_i18n::{self as i18n, Key};
use less_instance::{ARG_MINECRAFT_VERSION, VANILLA_PROVIDER_ID};
use rune::Tx;

use super::super::{EditErrorField, LessState, ToastKind};

impl LessState {
    /// Checks whether a version is accepted by the provider's wizard version argument.
    ///
    /// # Arguments
    ///
    /// * `provider_id` - Instance provider id used to look up the wizard definition.
    /// * `version` - Minecraft version string to validate.
    ///
    /// # Returns
    ///
    /// `true` when the provider has no version selection constraint or `version` is a listed option; `false` when it is not allowed.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let valid = state.edit_version_is_known("vanilla", "1.21.1");
    /// ```
    fn edit_version_is_known(&self, provider_id: &str, version: &str) -> bool {
        let Some(wizard) = self.wizard_definition_for(provider_id) else {
            return true;
        };
        let Some(argument) = wizard.argument(ARG_MINECRAFT_VERSION) else {
            return true;
        };
        match &argument.kind {
            less_instance::WizardArgumentKind::Text => true,
            less_instance::WizardArgumentKind::Select { options } => {
                options.iter().any(|option| option.value == version)
            }
        }
    }

    /// Validates the edit draft and saves changes into the active profile.
    ///
    /// # Arguments
    ///
    /// * `tx` - Rune transaction used to schedule timer wake-ups after saving.
    ///
    /// # Returns
    ///
    /// Nothing is returned; on success the instance is updated, persisted, the dialog closes with a toast, and on validation errors inline error fields are set.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.submit_edit_instance(&mut tx);
    /// ```
    pub fn submit_edit_instance(&mut self, tx: &mut Tx) {
        let Some(draft) = &self.instance_edit else {
            return;
        };
        let id = draft.id.clone();
        let name = draft.name.text.trim().to_string();
        if name.is_empty() {
            self.dialog_error = Some(i18n::tr(self.lang, Key::ErrInstanceNameEmpty).into());
            self.edit_error_field = Some(EditErrorField::Name);
            return;
        }
        let version = draft.version.trim().to_string();
        if version.is_empty() {
            self.dialog_error = Some(i18n::tr(self.lang, Key::ErrInstanceVersionRequired).into());
            self.edit_error_field = Some(EditErrorField::Version);
            return;
        }
        let loader = draft.loader;
        let provider = draft.provider.clone();
        let version_changed = version != draft.original_version;
        let loader_changed = loader != draft.original_loader || provider != draft.original_provider;
        if loader_changed && !less_instance::is_loader_supported(loader) {
            self.dialog_error = Some(i18n::tf(
                self.lang,
                Key::EditInstanceLoaderUnsupported,
                &[("loader", loader.label())],
            ));
            self.edit_error_field = Some(EditErrorField::Version);
            return;
        }
        let validation_provider = if less_instance::find_provider(&provider).is_some() {
            provider.clone()
        } else {
            VANILLA_PROVIDER_ID.to_string()
        };
        if !self.edit_version_is_known(&validation_provider, &version) {
            self.dialog_error =
                Some(i18n::tr(self.lang, Key::ErrInstanceVersionUnsupported).into());
            self.edit_error_field = Some(EditErrorField::Version);
            return;
        }
        let ram_gb = draft.ram_gb.clamp(less_core::MIN_RAM_GB, less_core::MAX_RAM_GB);
        let description = draft.description.text.trim().to_string();
        let jvm_args = draft.jvm_args.text.trim().to_string();
        let game_args = draft.game_args.text.trim().to_string();

        let Some(instance) = self.instances.iter_mut().find(|item| item.id == id) else {
            self.dialog_error = Some(i18n::tr(self.lang, Key::ErrInstanceDeleteNotFound).into());
            self.edit_error_field = Some(EditErrorField::General);
            return;
        };
        instance.name = name.clone();
        instance.version = version.clone();
        instance.loader = loader;
        instance.provider = provider.clone();
        instance.ram_gb = ram_gb;
        instance.description = description;
        instance.jvm_args = jvm_args;
        instance.game_args = game_args;

        if version_changed || loader_changed {
            self.verify_every_launch = true;
            self.sync_active_settings();
            self.add_log(
                LogLevel::Info,
                format!(
                    "[Instances] Changed version/loader for {name} (Minecraft {version}, {loader}); files will be verified on next launch"
                ),
            );
        }
        self.sync_active_instances();
        self.close_dialog();
        self.persist_profiles();
        self.add_log(
            LogLevel::Info,
            format!("[Instances] Updated instance {name} ({id})"),
        );
        self.toast(
            i18n::tf(self.lang, Key::ToastInstanceUpdated, &[("name", &name)]),
            ToastKind::Success,
        );
        let _ = tx;
        self.arm_timers(tx);
    }
}
