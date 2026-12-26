//! Onboarding profile picker actions and dropdown state.

use less_core::Nav;
use rune::Tx;

use crate::state::LessState;

impl LessState {
    /// Toggles the action dropdown for one onboarding profile row.
    pub fn toggle_onboarding_profile_menu(&mut self, id: &str) {
        if self.onboarding_profile_menu.as_deref() == Some(id) {
            self.onboarding_profile_menu = None;
        } else {
            self.onboarding_profile_menu = Some(id.to_string());
        }
    }

    /// Closes the onboarding profile action dropdown.
    pub fn close_onboarding_profile_menu(&mut self) {
        self.onboarding_profile_menu = None;
    }

    /// Enters an existing profile from the onboarding profile picker.
    pub fn choose_profile_from_onboarding(&mut self, index: usize, tx: &mut Tx) {
        if index >= self.accounts.len() {
            return;
        }
        self.onboarding_error = None;
        self.onboarded = true;
        self.nav = Nav::Home;
        self.close_onboarding_profile_menu();
        self.switch_account(index, tx);
    }
}
