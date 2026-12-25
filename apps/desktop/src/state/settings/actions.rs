//! RAM and launch preference toggles.

use less_core::LogLevel;
use less_i18n::{self as i18n, Key};
use rune::Tx;

use crate::state::{LessState, ToastKind};

impl LessState {
    pub fn set_ram(&mut self, value: f32) {
        let ram = value
            .round()
            .clamp(less_core::MIN_RAM_GB as f32, less_core::MAX_RAM_GB as f32)
            as u8;
        if let Some(instance) = self.selected_instance_mut() {
            instance.ram_gb = ram;
        }
        self.sync_active_instances();
        self.persist_profiles();
    }

    pub fn toggle_auto_console(&mut self, tx: &mut Tx) {
        self.auto_console = !self.auto_console;
        self.sync_active_settings();
        self.persist_profiles();
        let state = if self.auto_console {
            "enabled"
        } else {
            "disabled"
        };
        self.add_log(
            LogLevel::Info,
            format!("[Settings] Auto-open console {state}"),
        );
        self.toast(
            i18n::tr(self.lang, Key::ToastSettingsSaved),
            ToastKind::Success,
        );
        self.arm_timers(tx);
    }

    /// Toggles full re-verification of cached game files on every launch for this profile.
    pub fn toggle_verify_every_launch(&mut self, tx: &mut Tx) {
        self.verify_every_launch = !self.verify_every_launch;
        self.sync_active_settings();
        self.persist_profiles();
        let state = if self.verify_every_launch {
            "enabled"
        } else {
            "disabled"
        };
        self.add_log(
            LogLevel::Info,
            format!("[Settings] Re-verify game files every launch {state}"),
        );
        self.toast(
            i18n::tr(self.lang, Key::ToastSettingsSaved),
            ToastKind::Success,
        );
        self.arm_timers(tx);
    }
}
