//! General and instance settings section navigation.

use less_core::Nav;

use crate::state::LessState;

/// Section shown in the launcher-wide General settings view.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GeneralSettingsSection {
    #[default]
    General,
    Instances,
    Java,
    Updates,
    About,
}

/// Section shown in the per-instance settings view.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum InstanceSettingsSection {
    #[default]
    Performance,
    Java,
    Display,
    Launch,
}

impl LessState {
    /// Opens the instance settings view and remembers where to return on Back.
    pub fn open_instance_settings(&mut self) {
        if self.nav != Nav::InstanceSettings {
            self.instance_settings_return = self.nav;
        }
        self.nav = Nav::InstanceSettings;
        self.instance_menu_open = false;
        self.instance_actions_menu = None;
        self.sidebar_account_menu_open = false;
    }

    /// Returns from instance settings to the previous view.
    pub fn back_from_instance_settings(&mut self) {
        self.nav = self.instance_settings_return;
    }
}
