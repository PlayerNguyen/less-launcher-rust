//! Settings sync, localization refresh and theme switching.

use less_core::ThemeId;
use less_i18n::{self as i18n, Key, Lang};
use rune::Tx;

use crate::state::{LessState, ToastKind};

impl LessState {
    /// Saves the settings view controls into the active profile's settings.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing. Captures the current controls and stores them under the active profile when an account exists.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.sync_active_settings();
    /// ```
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
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing. Applies the stored active profile settings, falling back to new-profile defaults when none are saved.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.load_active_settings();
    /// ```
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
    ///
    /// # Arguments
    ///
    /// * `account_id` - Profile identifier whose saved settings are requested.
    ///
    /// # Returns
    ///
    /// A cloned [`less_core::AppSettings`] for the profile, or seeded defaults if none are stored.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let settings = state.settings_for("acc-1");
    /// ```
    pub fn settings_for(&self, account_id: &str) -> less_core::AppSettings {
        self.profile_settings
            .get(account_id)
            .cloned()
            .unwrap_or_else(|| self.new_profile_settings())
    }

    /// Refreshes localized seed content for `lang` without touching persistence.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing. Updates seeded instance content in the active and stored profile lists and reloads seeded modpacks for the current language.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.refresh_localized_content();
    /// ```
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
    ///
    /// # Arguments
    ///
    /// * `lang` - Target interface language; no-op when already active.
    /// * `tx` - Rune transaction used to arm timers after saving.
    ///
    /// # Returns
    ///
    /// Nothing. Updates the language, refreshes localized content, saves config and profiles, and shows a toast.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.set_lang(Lang::En, &mut tx);
    /// ```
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
    ///
    /// # Arguments
    ///
    /// * `theme` - Target theme identifier; no-op when already active.
    ///
    /// # Returns
    ///
    /// Nothing. Updates the theme, closes the theme picker, and syncs and persists active profile settings.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.set_theme(ThemeId::Light);
    /// ```
    pub fn set_theme(&mut self, theme: ThemeId) {
        if self.theme == theme {
            return;
        }
        self.theme = theme;
        self.theme_select_open = false;
        self.sync_active_settings();
        self.persist_profiles();
    }
}
