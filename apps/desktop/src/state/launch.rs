//! Launch and modpack actions.

use std::path::PathBuf;

use less_core::{Instance, LogLevel};
use less_i18n::{self as i18n, Key};
use less_launch::{LaunchRequest, LaunchUpdateKind, auth_for_account};
use rune::Tx;

use super::{LessState, ToastKind};

impl LessState {
    /// Logs a launch update and shows toast feedback for started or failed launches.
    ///
    /// # Arguments
    ///
    /// * `update` - Launch state update containing its kind, severity level and message.
    ///
    /// # Returns
    ///
    /// Nothing is returned; non-progress updates are appended to the log, and started or failed
    /// launches emit a toast notification.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.apply_update(update);
    /// ```
    pub(crate) fn apply_update(&mut self, update: less_launch::LaunchUpdate) {
        let progress_only = update.kind == LaunchUpdateKind::Progress;
        if !progress_only {
            self.add_log(update.level, update.message.clone());
        }
        if update.kind == LaunchUpdateKind::Started {
            let name = self.launch.instance_name().to_string();
            self.toast(
                i18n::tf(self.lang, Key::ToastLaunched, &[("name", &name)]),
                ToastKind::Success,
            );
        } else if update.kind == LaunchUpdateKind::Failed {
            self.toast(update.message, ToastKind::Warning);
        }
    }

    /// Builds a real launch request from the active profile, instance and launch settings.
    ///
    /// # Arguments
    ///
    /// * `inst` - Instance being launched; supplies game/JVM arguments, RAM and the instance
    ///   payload.
    ///
    /// # Returns
    ///
    /// A `LaunchRequest` populated with authentication for the active account, the active Java
    /// profile's path and arguments, instance arguments, RAM, endpoints, Microsoft config,
    /// optional data root and optional positive resolution.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let request = state.build_launch_request(&instance);
    /// ```
    pub fn build_launch_request(&self, inst: &Instance) -> LaunchRequest {
        let account = self.accounts.get(self.active_account);
        let auth = account
            .map(auth_for_account)
            .unwrap_or_else(|| less_launch::LaunchAuth::offline("Player", "offline-player"));
        let java_path = self
            .java_profiles
            .get(self.active_java_profile.min(self.java_profiles.len().saturating_sub(1)))
            .and_then(|profile| profile.path.as_deref())
            .map(str::trim)
            .filter(|path| !path.is_empty())
            .map(PathBuf::from);
        let mut jvm_args = self
            .java_profiles
            .get(self.active_java_profile.min(self.java_profiles.len().saturating_sub(1)))
            .map(|profile| {
                profile
                    .jvm_args
                    .split_whitespace()
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        jvm_args.extend(inst.jvm_args.split_whitespace().map(str::to_string));
        let game_args: Vec<String> =
            inst.game_args.split_whitespace().map(str::to_string).collect();
        let width = self.res_width.text.trim().parse::<u32>().ok();
        let height = self.res_height.text.trim().parse::<u32>().ok();
        let mut request = LaunchRequest::new(inst.clone(), auth)
            .with_ram_mb(u32::from(inst.ram_gb.max(1)) * 1024)
            .with_jvm_args(jvm_args)
            .with_game_args(game_args)
            .with_verify_every_launch(self.verify_every_launch)
            .with_endpoints(self.launch_endpoints.clone())
            .with_microsoft_config(self.launch_microsoft.clone());
        if let Some(path) = java_path {
            request = request.with_java_path(path);
        }
        if let Some(root) = &self.launch_data_root {
            request = request.with_data_root(root.clone());
        }
        if let (Some(width), Some(height)) = (width, height)
            && width > 0
            && height > 0
        {
            request = request.with_resolution(width, height);
        }
        request
    }

    /// Starts or stops the selected instance launch depending on the current launch phase.
    ///
    /// # Arguments
    ///
    /// * `tx` - Mutable Rune transaction used to arm launcher timers after handling input.
    ///
    /// # Returns
    ///
    /// Nothing is returned; a busy/running launch is stopped immediately, otherwise a real
    /// request is begun when enabled or a simulated launch starts, with logs and toasts
    /// recorded as needed.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.handle_launch(&mut tx);
    /// ```
    pub fn handle_launch(&mut self, tx: &mut Tx) {
        let phase = self.launch.phase();
        // Clicking while busy or running cancels/kills the activity immediately.
        if phase.is_busy() || phase.is_running() {
            if let Some(update) = self.launch.stop() {
                self.add_log(update.level, update.message);
            }
            self.toast(i18n::tr(self.lang, Key::ToastStopped), ToastKind::Info);
            self.arm_timers(tx);
            return;
        }
        let Some(inst) = self.selected_instance().cloned() else {
            self.toast(
                i18n::tr(self.lang, Key::LaunchNoInstance),
                ToastKind::Warning,
            );
            self.arm_timers(tx);
            return;
        };
        if self.real_launch {
            let request = self.build_launch_request(&inst);
            if let Some(update) = self.launch.begin_request(self.clock, request) {
                self.apply_update(update);
                self.arm_timers(tx);
            }
            return;
        }
        if let Some(update) = self.launch.begin(self.clock, &inst) {
            self.apply_update(update);
            self.arm_timers(tx);
        }
    }

    /// Queues the modpack at `index` for installation and records user feedback.
    ///
    /// # Arguments
    ///
    /// * `index` - Zero-based index of the modpack in the state's modpack list.
    /// * `tx` - Mutable Rune transaction used to arm launcher timers after queuing.
    ///
    /// # Returns
    ///
    /// Nothing is returned; new modpacks are added to the installed list with a log and success
    /// toast, while already-queued packs produce an informational toast.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.install_modpack(0, &mut tx);
    /// ```
    pub fn install_modpack(&mut self, index: usize, tx: &mut Tx) {
        let Some(pack) = self.modpacks.get(index).cloned() else {
            return;
        };
        if self.installed_packs.iter().any(|n| n == &pack.name) {
            self.toast(
                i18n::tf(self.lang, Key::ToastPackQueued, &[("name", &pack.name)]),
                ToastKind::Info,
            );
            self.arm_timers(tx);
            return;
        }
        self.add_log(
            LogLevel::Info,
            format!(
                "[Modpack] Queued {} ({} {}) for download...",
                pack.name, pack.loader, pack.version
            ),
        );
        self.installed_packs.push(pack.name.clone());
        self.toast(
            i18n::tf(self.lang, Key::ToastPackAdding, &[("name", &pack.name)]),
            ToastKind::Success,
        );
        self.arm_timers(tx);
    }
}
