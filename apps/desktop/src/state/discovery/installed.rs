//! Installed resource detection and uninstall actions.

use less_core::LogLevel;
use less_discovery::ResourceProject;
use less_i18n::{self as i18n, Key};
use rune::Tx;

use super::installed_files::matching_files;
use crate::state::{LessState, ToastKind};

impl LessState {
    /// Checks whether `project` is installed in the selected instance.
    /// # Arguments
    /// * `project` - Resource project to check.
    /// # Returns
    /// `true` when installed this session or when a matching file exists on disk.
    /// # Examples
    /// ```rust,ignore
    /// let installed = state.discovery_project_installed(&project);
    /// ```
    pub fn discovery_project_installed(&self, project: &ResourceProject) -> bool {
        let Some(instance) = self.selected_instance() else {
            return false;
        };
        let key = format!("{}:{}", instance.id, project.id);
        if self.discovery_installed.iter().any(|item| item == &key) {
            return true;
        }
        if self.launch_data_root.is_none() && cfg!(test) {
            return false;
        }
        let Ok(game_dir) = self.instance_game_dir(instance) else {
            return false;
        };
        !matching_files(&game_dir, project).is_empty()
    }

    /// Opens the project's Modrinth page in the system browser.
    /// # Arguments
    /// * `project` - Resource project whose page should open.
    /// * `tx` - Rune transaction used to open the URL and schedule wake-ups.
    /// # Returns
    /// Nothing is returned; the menu closes and failures are logged and toasted.
    /// # Examples
    /// ```rust,ignore
    /// state.open_resource_website(&project, &mut tx);
    /// ```
    pub fn open_resource_website(&mut self, project: &ResourceProject, tx: &mut Tx) {
        let slug = project.slug.trim();
        let slug = if slug.is_empty() {
            project.id.as_str()
        } else {
            slug
        };
        let url = format!(
            "https://modrinth.com/{}/{}",
            project.resource_type.code(),
            slug
        );
        self.discovery_installed_menu = None;
        match tx.open_url(&url) {
            Ok(()) => self.add_log(
                LogLevel::Info,
                format!("[Discovery] Opened website for {}", project.title),
            ),
            Err(error) => {
                let error = error.to_string();
                self.add_log(
                    LogLevel::Error,
                    format!("[Discovery] Could not open website for {}: {error}", project.title),
                );
                self.toast(
                    i18n::tf(self.lang, Key::ToastOpenWebsiteFailed, &[("error", &error)]),
                    ToastKind::Warning,
                );
            }
        }
        self.arm_timers(tx);
    }

    /// Removes `project` from the selected instance and clears its installed state.
    /// # Arguments
    /// * `project` - Resource project to uninstall.
    /// * `tx` - Rune transaction used to schedule timer wake-ups.
    /// # Returns
    /// Nothing is returned; matching files are removed and logs/toasts report the result.
    /// # Examples
    /// ```rust,ignore
    /// state.uninstall_resource(&project, &mut tx);
    /// ```
    pub fn uninstall_resource(&mut self, project: &ResourceProject, tx: &mut Tx) {
        let Some(instance) = self.selected_instance().cloned() else {
            return;
        };
        let key = format!("{}:{}", instance.id, project.id);
        self.discovery_installed.retain(|item| item != &key);
        let mut removed = 0usize;
        let mut failures = Vec::new();
        let scan_disk = self.launch_data_root.is_some() || !cfg!(test);
        if scan_disk
            && let Ok(game_dir) = self.instance_game_dir(&instance)
        {
            for path in matching_files(&game_dir, project) {
                match std::fs::remove_file(&path) {
                    Ok(()) => removed += 1,
                    Err(error) => failures.push(error.to_string()),
                }
            }
        }
        self.discovery_installed_menu = None;
        if failures.is_empty() {
            self.add_log(
                LogLevel::Info,
                format!(
                    "[Discovery] Uninstalled {} for {} ({removed} files)",
                    project.title, instance.name
                ),
            );
            self.toast(
                i18n::tf(
                    self.lang,
                    Key::ToastResourceUninstalled,
                    &[("name", &project.title)],
                ),
                ToastKind::Success,
            );
        } else {
            let error = failures.join("; ");
            self.add_log(
                LogLevel::Error,
                format!("[Discovery] Could not uninstall {}: {error}", project.title),
            );
            self.toast(
                i18n::tf(
                    self.lang,
                    Key::ToastResourceUninstallFailed,
                    &[("name", &project.title), ("error", &error)],
                ),
                ToastKind::Warning,
            );
        }
        self.arm_timers(tx);
    }
}
