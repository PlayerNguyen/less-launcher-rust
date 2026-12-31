//! Installing a discovered resource into the selected instance folder.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use less_core::LogLevel;
use less_discovery::{ResourceProject, loader_id};
use less_i18n::{self as i18n, Key};
use less_paths::AppPaths;
use rune::Tx;

use super::DiscoveryInstallJob;
use crate::state::{LessState, ToastKind};

impl LessState {
/// Starts installing a resource into the selected instance or marks it installed in demo mode.
/// # Arguments
/// * `project` - Resource project being rendered.
/// * `x` - Input value.
/// # Returns
/// Nothing is returned; a worker job, log and toast are scheduled.
/// # Examples
/// ```rust,ignore
/// let _ = value.install_resource(/* value */, /* value */);
/// ```
    pub fn install_resource(&mut self, project: &ResourceProject, tx: &mut Tx) {
        let Some(instance) = self.selected_instance().cloned() else {
            return;
        };
        if self.discovery_project_installed(project) || self.discovery_is_installing(&project.id) {
            return;
        }
        if !project.is_compatible(instance.loader) {
            return;
        }
        if !self.real_discovery {
            let key = format!("{}:{}", instance.id, project.id);
            self.discovery_installed.push(key);
            self.add_log(
                LogLevel::Info,
                format!(
                    "[Discovery] Installed {} ({}) for {}",
                    project.title,
                    project.resource_type.folder_name(),
                    instance.name
                ),
            );
            let title = project.title.clone();
            self.toast(
                i18n::tf(self.lang, Key::ToastResourceInstalled, &[("name", &title)]),
                ToastKind::Success,
            );
            self.arm_timers(tx);
            return;
        }
        let title = project.title.clone();
        let log = format!("[Discovery] Installing {title} for {}...", instance.name);
        self.add_log(LogLevel::Info, log);
        let slot: Arc<Mutex<Option<std::result::Result<PathBuf, String>>>> = Default::default();
        let worker_slot = Arc::clone(&slot);
        let base = self
            .discovery_api_base
            .clone()
            .unwrap_or_else(|| less_discovery::MODRINTH_API_BASE.to_string());
        let project_id = project.id.clone();
        let resource_type = project.resource_type;
        let loader = (resource_type == less_discovery::ResourceType::Mod)
            .then(|| loader_id(instance.loader))
            .flatten();
        let game_version = instance.version.clone();
        let data_root = self.launch_data_root.clone();
        let cache_root = self.disk_cache_root();
        let instance_id = instance.id.clone();
        std::thread::spawn(move || {
            let result = (|| -> less_error::Result<PathBuf> {
                let client = super::cache::modrinth_client(base, cache_root);
                let paths = AppPaths::resolve(data_root.as_deref())?;
                let game_dir = paths.game_dir(&instance_id)?;
                let dest_dir = game_dir.join(resource_type.folder_name());
                client.install_latest(&project_id, loader, Some(&game_version), &dest_dir)
            })()
            .map_err(|error| error.to_string());
            if let Ok(mut guard) = worker_slot.lock() {
                *guard = Some(result);
            }
        });
        self.discovery_install_jobs.push(DiscoveryInstallJob {
            project_id: project.id.clone(),
            title,
            instance_id: instance.id,
            result: slot,
        });
        self.arm_timers(tx);
    }

/// Applies completed resource install jobs to state and user feedback.
/// # Arguments
/// No arguments.
/// # Returns
/// `true` when any install job completed and changed visible state.
/// # Examples
/// ```rust,ignore
/// let _ = value.poll_discovery_installs();
/// ```
    pub(crate) fn poll_discovery_installs(&mut self) -> bool {
        let mut dirty = false;
        let mut index = 0;
        while index < self.discovery_install_jobs.len() {
            let result = crate::state::take_worker_result(&self.discovery_install_jobs[index].result);
            let Some(result) = result else {
                index += 1;
                continue;
            };
            let job = self.discovery_install_jobs.remove(index);
            dirty = true;
            match result {
                Ok(path) => {
                    let key = format!("{}:{}", job.instance_id, job.project_id);
                    self.discovery_installed.push(key);
                    self.add_log(
                        LogLevel::Info,
                        format!("[Discovery] Installed {} at {}", job.title, path.display()),
                    );
                    self.toast(
                        i18n::tf(
                            self.lang,
                            Key::ToastResourceInstalled,
                            &[("name", &job.title)],
                        ),
                        ToastKind::Success,
                    );
                }
                Err(error) => {
                    self.add_log(
                        LogLevel::Error,
                        format!("[Discovery] Failed to install {}: {error}", job.title),
                    );
                    let message = i18n::tf(
                        self.lang,
                        Key::ToastResourceInstallFailed,
                        &[("name", &job.title), ("error", &error)],
                    );
                    self.toast(message, ToastKind::Warning);
                }
            }
        }
        dirty
    }
}
