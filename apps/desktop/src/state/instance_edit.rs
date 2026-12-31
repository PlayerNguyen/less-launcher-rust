//! Edit-instance dialog state and draft values.

mod submit;

use less_core::{Instance, Loader};
use rune::TextEdit;

use super::LessState;

/// Field that owns the current inline validation error in the edit-instance dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditErrorField {
    Name,
    Version,
    General,
}

/// Draft values for editing an existing instance in the active profile.
pub struct InstanceEditDraft {
    pub id: String,
    pub original_version: String,
    pub original_loader: Loader,
    pub original_provider: String,
    pub name: TextEdit,
    pub version: String,
    pub version_open: bool,
    pub loader: Loader,
    pub provider: String,
    pub ram_gb: u8,
    pub description: TextEdit,
    pub jvm_args: TextEdit,
    pub game_args: TextEdit,
    /// Whether the advanced arguments section is expanded.
    pub advanced_open: bool,
}

impl InstanceEditDraft {
    /// Builds an edit draft initialized from an existing instance's current fields.
    ///
    /// # Arguments
    ///
    /// * `instance` - Instance whose editable fields are copied into the draft.
    ///
    /// # Returns
    ///
    /// A new `InstanceEditDraft` containing the instance's current values with advanced options collapsed.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let draft = InstanceEditDraft::from_instance(&state.instances[0]);
    /// assert_eq!(draft.id, state.instances[0].id);
    /// ```
    pub fn from_instance(instance: &Instance) -> Self {
        let mut name = TextEdit::default();
        name.replace_text(&instance.name);
        let mut description = TextEdit::default();
        description.replace_text(&instance.description);
        let mut jvm_args = TextEdit::default();
        jvm_args.replace_text(&instance.jvm_args);
        let mut game_args = TextEdit::default();
        game_args.replace_text(&instance.game_args);
        Self {
            id: instance.id.clone(),
            original_version: instance.version.clone(),
            original_loader: instance.loader,
            original_provider: instance.provider.clone(),
            name,
            version: instance.version.clone(),
            version_open: false,
            loader: instance.loader,
            provider: instance.provider.clone(),
            ram_gb: instance.ram_gb,
            description,
            jvm_args,
            game_args,
            advanced_open: false,
        }
    }

    /// Reports whether the draft's version, loader, or provider differs from the original instance.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// `true` when the trimmed version, loader, or provider differs from the original values, otherwise `false`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// if draft.version_or_loader_changed() {
    ///     state.verify_every_launch = true;
    /// }
    /// ```
    pub fn version_or_loader_changed(&self) -> bool {
        self.version.trim() != self.original_version
            || self.loader != self.original_loader
            || self.provider != self.original_provider
    }
}

impl LessState {
    /// Prepares the edit dialog for instance `id` in the active profile.
    ///
    /// # Arguments
    ///
    /// * `id` - Instance id to load into the edit draft.
    ///
    /// # Returns
    ///
    /// `true` when the instance exists and the edit draft is initialized, or `false` after logging a warning when it is missing.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// if state.begin_edit_instance("instance-1") {
    ///     state.dialog = Dialog::EditInstance("instance-1".into());
    /// }
    /// ```
    pub fn begin_edit_instance(&mut self, id: &str) -> bool {
        let Some(instance) = self.instances.iter().find(|item| item.id == id) else {
            self.add_log(
                less_core::LogLevel::Warn,
                format!("[Instances] Cannot edit missing instance {id}"),
            );
            return false;
        };
        self.instance_edit = Some(InstanceEditDraft::from_instance(instance));
        self.edit_error_field = None;
        if self.auto_fetch_manifest
            && self.wizard_versions.is_none()
            && self.wizard_manifest_job.is_none()
        {
            self.start_manifest_fetch();
        }
        true
    }

    /// Sets the edit draft's Minecraft version, closes the version dropdown, and clears errors.
    ///
    /// # Arguments
    ///
    /// * `version` - Minecraft version string; surrounding whitespace is trimmed.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the draft version is updated when a draft is open and dialog errors are cleared.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.set_edit_version("1.21.1");
    /// ```
    pub fn set_edit_version(&mut self, version: &str) {
        if let Some(draft) = &mut self.instance_edit {
            draft.version = version.trim().to_string();
            draft.version_open = false;
        }
        self.dialog_error = None;
        self.edit_error_field = None;
    }

    /// Switches the edit draft to a supported loader and its provider.
    ///
    /// # Arguments
    ///
    /// * `loader` - Loader variant to select for the draft.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the draft's loader and provider are updated when the provider exists, and dialog errors are cleared.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.set_edit_loader(Loader::Fabric);
    /// ```
    pub fn set_edit_loader(&mut self, loader: Loader) {
        let provider_id = loader.label().to_ascii_lowercase();
        let Some(provider) = less_instance::find_provider(&provider_id) else {
            return;
        };
        if let Some(draft) = &mut self.instance_edit {
            draft.loader = loader;
            draft.provider = provider.id().to_string();
        }
        self.dialog_error = None;
        self.edit_error_field = None;
    }

    /// Toggles the advanced JVM/game argument section in the edit dialog.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing is returned; `advanced_open` is toggled when an edit draft is open.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.toggle_edit_advanced();
    /// ```
    pub fn toggle_edit_advanced(&mut self) {
        if let Some(draft) = &mut self.instance_edit {
            draft.advanced_open = !draft.advanced_open;
        }
    }

    /// Toggles the version dropdown open state in the edit dialog.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing is returned; `version_open` is inverted when an edit draft is open.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.toggle_edit_version_select();
    /// ```
    pub fn toggle_edit_version_select(&mut self) {
        if let Some(draft) = &mut self.instance_edit {
            draft.version_open = !draft.version_open;
        }
    }

    /// Sets the edit draft's RAM allocation in gigabytes, clamped to the launcher limits.
    ///
    /// # Arguments
    ///
    /// * `value` - Requested RAM amount in gigabytes; rounded and clamped to the supported range.
    ///
    /// # Returns
    ///
    /// Nothing is returned; `ram_gb` is updated when an edit draft is open.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.set_edit_ram(4.0);
    /// ```
    pub fn set_edit_ram(&mut self, value: f32) {
        if let Some(draft) = &mut self.instance_edit {
            draft.ram_gb = (value.round() as u8)
                .clamp(less_core::MIN_RAM_GB, less_core::MAX_RAM_GB);
        }
    }
}
