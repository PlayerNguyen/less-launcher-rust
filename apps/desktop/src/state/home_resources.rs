//! Browse and delete files inside an instance's resource folders.

use less_core::LogLevel;
use less_discovery::ResourceType;
use less_i18n::{self as i18n, Key};
use less_paths::safe_join;
use rune::Tx;

use crate::state::{LessState, ToastKind};

/// One file stored inside an instance resource folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstanceResource {
    /// File name shown to the user.
    pub name: String,
    /// File size in bytes.
    pub size_bytes: u64,
}

impl LessState {
    /// Lists files in the selected instance folder for `resource_type`.
    /// # Arguments
    /// * `resource_type` - Resource folder category to scan.
    /// # Returns
    /// Files sorted alphabetically by name, empty when no instance or folder exists.
    /// # Examples
    /// ```rust,ignore
    /// let files = state.instance_resources(ResourceType::Mod);
    /// ```
    pub fn instance_resources(&self, resource_type: ResourceType) -> Vec<InstanceResource> {
        let Some(instance) = self.selected_instance() else {
            return Vec::new();
        };
        let Ok(game_dir) = self.instance_game_dir(instance) else {
            return Vec::new();
        };
        let folder = game_dir.join(resource_type.folder_name());
        let Ok(entries) = std::fs::read_dir(&folder) else {
            return Vec::new();
        };
        let mut items: Vec<InstanceResource> = entries
            .flatten()
            .filter(|entry| entry.path().is_file())
            .filter_map(|entry| {
                let name = entry.file_name().to_str()?.to_string();
                if name.starts_with('.') {
                    return None;
                }
                let size_bytes = entry.metadata().map(|meta| meta.len()).unwrap_or(0);
                Some(InstanceResource { name, size_bytes })
            })
            .collect();
        items.sort_by(|left, right| {
            left.name
                .to_lowercase()
                .cmp(&right.name.to_lowercase())
                .then_with(|| left.name.cmp(&right.name))
        });
        items
    }

    /// Counts files in the selected instance folder for `resource_type`.
    /// # Arguments
    /// * `resource_type` - Resource folder category to count.
    /// # Returns
    /// Number of files currently present in the folder.
    /// # Examples
    /// ```rust,ignore
    /// let count = state.instance_resource_count(ResourceType::Mod);
    /// ```
    pub fn instance_resource_count(&self, resource_type: ResourceType) -> usize {
        self.instance_resources(resource_type).len()
    }

    /// Deletes one file from the selected instance resource folder.
    /// # Arguments
    /// * `resource_type` - Resource folder category.
    /// * `name` - File name inside the resource folder.
    /// * `tx` - Rune transaction used to arm timer wake-ups.
    /// # Returns
    /// Nothing is returned; the file is removed and logs/toasts report the outcome.
    /// # Examples
    /// ```rust,ignore
    /// state.delete_instance_resource(ResourceType::Mod, "sodium.jar", &mut tx);
    /// ```
    pub fn delete_instance_resource(
        &mut self,
        resource_type: ResourceType,
        name: &str,
        tx: &mut Tx,
    ) {
        let Some(instance) = self.selected_instance().cloned() else {
            return;
        };
        let result = (|| -> std::result::Result<String, String> {
            let game_dir = self
                .instance_game_dir(&instance)
                .map_err(|err| err.to_string())?;
            let folder = game_dir.join(resource_type.folder_name());
            let path = safe_join(&folder, name).map_err(|err| err.to_string())?;
            std::fs::remove_file(&path)
                .map_err(|err| err.to_string())?;
            Ok(path.display().to_string())
        })();
        match result {
            Ok(path) => {
                self.add_log(
                    LogLevel::Info,
                    format!("[Instances] Deleted resource {name} for {} ({path})", instance.name),
                );
                self.toast(
                    i18n::tf(self.lang, Key::ToastResourceDeleted, &[("name", name)]),
                    ToastKind::Success,
                );
            }
            Err(error) => {
                self.add_log(
                    LogLevel::Error,
                    format!("[Instances] Could not delete resource {name}: {error}"),
                );
                self.toast(
                    i18n::tf(
                        self.lang,
                        Key::ToastResourceDeleteFailed,
                        &[("name", name), ("error", &error)],
                    ),
                    ToastKind::Warning,
                );
            }
        }
        self.arm_timers(tx);
    }
}
