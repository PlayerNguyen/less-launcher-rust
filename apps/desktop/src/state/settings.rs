//! Settings, language switching and shared settings controls.

use less_core::{AppSettings, JavaProfile, LogLevel};
use less_i18n::{self as i18n, Key, Lang};
use rune::Tx;

use super::{LessState, ToastKind};

impl LessState {
    /// Captures the current settings controls as an [`AppSettings`] value.
    fn capture_settings(&mut self) -> AppSettings {
        self.commit_java_draft();
        let defaults = AppSettings::default();
        let active_index = self
            .active_java_profile
            .min(self.java_profiles.len().saturating_sub(1));
        let active = self.java_profiles.get(active_index);
        AppSettings {
            language: self.lang.code().to_string(),
            java_path: active.and_then(|profile| profile.path.clone()),
            width: self
                .res_width
                .text
                .trim()
                .parse::<u32>()
                .ok()
                .filter(|w| *w > 0)
                .unwrap_or(defaults.width),
            height: self
                .res_height
                .text
                .trim()
                .parse::<u32>()
                .ok()
                .filter(|h| *h > 0)
                .unwrap_or(defaults.height),
            jvm_args: active
                .map(|profile| profile.jvm_args.clone())
                .unwrap_or_default(),
            auto_open_console: self.auto_console,
            verify_every_launch: self.verify_every_launch,
            java_profiles: self.java_profiles.clone(),
            active_java_profile: active.map(|profile| profile.id.clone()),
        }
    }

    /// Copies settings into the settings view controls.
    fn apply_settings(&mut self, settings: &AppSettings) {
        if let Some(lang) = Lang::from_code(&settings.language)
            && self.lang != lang
        {
            self.lang = lang;
            self.lang_select_open = false;
            self.refresh_localized_content();
        }
        self.java_profiles = if settings.java_profiles.is_empty() {
            vec![JavaProfile {
                id: "java-21".into(),
                name: "Java 21".into(),
                major: 21,
                path: settings.java_path.clone(),
                jvm_args: settings.jvm_args.clone(),
            }]
        } else {
            settings.java_profiles.clone()
        };
        self.active_java_profile = settings
            .active_java_profile
            .as_deref()
            .and_then(|id| {
                self.java_profiles
                    .iter()
                    .position(|profile| profile.id == id)
            })
            .unwrap_or(0);
        // Legacy or manually-built settings may only set top-level java fields.
        if let Some(active) = self.java_profiles.get_mut(self.active_java_profile) {
            active.path = settings.java_path.clone();
            active.jvm_args = settings.jvm_args.clone();
        }
        self.java_dialog = None;
        self.load_java_draft(self.active_java_profile);
        self.res_width.replace_text(&settings.width.to_string());
        self.res_height.replace_text(&settings.height.to_string());
        self.auto_console = settings.auto_open_console;
        self.verify_every_launch = settings.verify_every_launch;
    }

    /// Saves the settings view controls into the active profile's settings.
    pub fn sync_active_settings(&mut self) {
        let Some(account_id) = self
            .accounts
            .get(self.active_account)
            .map(|account| account.id.clone())
        else {
            return;
        };
        let settings = self.capture_settings();
        self.profile_settings.insert(account_id, settings);
    }

    /// Loads the active profile's settings into the settings view controls.
    pub fn load_active_settings(&mut self) {
        let Some(account) = self.accounts.get(self.active_account) else {
            return;
        };
        let settings = self
            .profile_settings
            .get(&account.id)
            .cloned()
            .unwrap_or_default();
        self.apply_settings(&settings);
    }

    /// Returns the stored settings for a profile id, or defaults when none were saved.
    pub fn settings_for(&self, account_id: &str) -> AppSettings {
        self.profile_settings
            .get(account_id)
            .cloned()
            .unwrap_or_default()
    }

    /// Refreshes localized seed content for `lang` without touching persistence.
    fn refresh_localized_content(&mut self) {
        let lang = self.lang;
        let localized = i18n::seed_instances(lang);
        for instances in self.profile_instances.values_mut() {
            super::refresh_seed_instances(instances, &localized);
        }
        super::refresh_seed_instances(&mut self.instances, &localized);
        self.modpacks = i18n::seed_modpacks(lang);
    }

    /// Switches the interface language and refreshes localized seed content.
    pub fn set_lang(&mut self, lang: Lang, tx: &mut Tx) {
        if self.lang == lang {
            return;
        }
        self.lang = lang;
        self.lang_select_open = false;
        self.refresh_localized_content();
        self.sync_active_settings();
        self.persist_profiles();
        self.toast(
            i18n::tr(lang, Key::ToastLanguageChanged),
            ToastKind::Success,
        );
        self.arm_timers(tx);
    }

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
