//! Settings sync, localization refresh and theme switching.

use less_core::ThemeId;
use less_i18n::{self as i18n, Key, Lang};
use rune::Tx;

use crate::state::{LessState, ToastKind};

impl LessState {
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
        let Some(account_id) = self
            .accounts
            .get(self.active_account)
            .map(|account| account.id.clone())
        else {
            return;
        };
        let settings = self
            .profile_settings
            .get(&account_id)
            .cloned()
            .unwrap_or_else(|| self.new_profile_settings());
        self.apply_settings(&settings);
    }

    /// Returns the stored settings for a profile id, or seeded defaults when none were saved.
    pub fn settings_for(&self, account_id: &str) -> less_core::AppSettings {
        self.profile_settings
            .get(account_id)
            .cloned()
            .unwrap_or_else(|| self.new_profile_settings())
    }

    /// Refreshes localized seed content for `lang` without touching persistence.
    pub(crate) fn refresh_localized_content(&mut self) {
        let lang = self.lang;
        let localized = i18n::seed_instances(lang);
        for instances in self.profile_instances.values_mut() {
            super::super::refresh_seed_instances(instances, &localized);
        }
        super::super::refresh_seed_instances(&mut self.instances, &localized);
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
        self.app_config.language = lang.code().to_string();
        self.save_app_config();
        self.sync_active_settings();
        self.persist_profiles();
        self.toast(
            i18n::tr(lang, Key::ToastLanguageChanged),
            ToastKind::Success,
        );
        self.arm_timers(tx);
    }

    /// Switches the active visual theme and saves it to the profile.
    pub fn set_theme(&mut self, theme: ThemeId) {
        if self.theme == theme {
            return;
        }
        self.theme = theme;
        self.theme_select_open = false;
        self.app_config.theme = theme;
        self.save_app_config();
        self.sync_active_settings();
        self.persist_profiles();
    }
}
