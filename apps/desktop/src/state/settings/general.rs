//! Launcher-wide General settings actions and config syncing.

use less_core::LogLevel;
use less_i18n::{self as i18n, Key};
use rune::Tx;

use crate::state::{LessState, ToastKind};

fn parse_positive_u32(text: &str) -> Option<u32> {
    text.trim().parse::<u32>().ok().filter(|value| *value > 0)
}

impl LessState {
    /// Sets the default RAM (GB) for new instances and saves the launcher config.
    pub fn set_default_ram(&mut self, value: f32) {
        let ram = value
            .round()
            .clamp(less_core::MIN_RAM_GB as f32, less_core::MAX_RAM_GB as f32)
            as u8;
        if self.app_config.default_ram_gb != ram {
            self.app_config.default_ram_gb = ram;
            self.save_app_config();
        }
    }

    /// Copies the General settings text controls into the launcher config when valid.
    pub fn sync_general_config(&mut self) {
        let mut changed = false;
        if let Some(width) = parse_positive_u32(&self.default_width.text)
            && self.app_config.width != width
        {
            self.app_config.width = width;
            changed = true;
        }
        if let Some(height) = parse_positive_u32(&self.default_height.text)
            && self.app_config.height != height
        {
            self.app_config.height = height;
            changed = true;
        }
        let java_path = {
            let trimmed = self.default_java_path.text.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_string())
        };
        if self.app_config.java_path != java_path {
            self.app_config.java_path = java_path;
            changed = true;
        }
        let jvm_args = self.default_jvm_args.text.trim().to_string();
        if self.app_config.jvm_args != jvm_args {
            self.app_config.jvm_args = jvm_args;
            changed = true;
        }
        if changed {
            self.save_app_config();
        }
    }

    /// Refreshes the General settings text controls from the launcher config.
    pub(crate) fn sync_general_fields_from_config(&mut self) {
        self.default_width
            .replace_text(&self.app_config.width.to_string());
        self.default_height
            .replace_text(&self.app_config.height.to_string());
        self.default_java_path
            .replace_text(self.app_config.java_path.as_deref().unwrap_or(""));
        self.default_jvm_args.replace_text(&self.app_config.jvm_args);
    }

    /// Detects a Java runtime and stores it as the default Java path.
    pub fn detect_default_java(&mut self, tx: &mut Tx) {
        let extra_roots = [self.jre_install_root()];
        let detected = less_jre::find_java_for_major_in(21, &extra_roots)
            .map(|path| path.to_string_lossy().into_owned())
            .or_else(less_jre::find_java_path);
        if let Some(path) = detected {
            self.default_java_path.replace_text(path.clone());
            self.app_config.java_path = Some(path.clone());
            self.save_app_config();
            self.add_log(
                LogLevel::Info,
                format!("[System] Auto-detected Java at {path}"),
            );
            self.toast(
                i18n::tr(self.lang, Key::SettingsAutoDetectToast),
                ToastKind::Success,
            );
        } else {
            self.add_log(LogLevel::Warn, "[System] No Java installation found");
            self.toast(
                i18n::tr(self.lang, Key::GeneralJavaDetectNotFound),
                ToastKind::Warning,
            );
        }
        self.arm_timers(tx);
    }
}
