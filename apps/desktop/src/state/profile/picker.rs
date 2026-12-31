//! Onboarding profile picker actions and dropdown state.

use less_core::Nav;
use rune::Tx;

use crate::state::LessState;

impl LessState {
    /// Toggles the action dropdown for one onboarding profile row.
    ///
    /// # Arguments
    ///
    /// * `id` - Profile row identifier; the same id closes the menu if already open, otherwise opens it for that row.
    ///
    /// # Returns
    ///
    /// Nothing. Updates the onboarding profile dropdown state in place.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.toggle_onboarding_profile_menu("acc-1");
    /// ```
    pub fn toggle_onboarding_profile_menu(&mut self, id: &str) {
        if self.onboarding_profile_menu.as_deref() == Some(id) {
            self.onboarding_profile_menu = None;
        } else {
            self.onboarding_profile_menu = Some(id.to_string());
        }
    }

    /// Closes the onboarding profile action dropdown.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing. Clears the stored onboarding profile dropdown identifier.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.close_onboarding_profile_menu();
    /// ```
    pub fn close_onboarding_profile_menu(&mut self) {
        self.onboarding_profile_menu = None;
    }

    /// Enters an existing profile from the onboarding profile picker.
    ///
    /// # Arguments
    ///
    /// * `index` - Zero-based index of the account in the accounts list; out-of-range indices are ignored.
    /// * `tx` - Rune transaction used to arm timers after switching profiles.
    ///
    /// # Returns
    ///
    /// Nothing. Marks onboarding complete, navigates home, closes the profile menu, and switches to the selected account.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.choose_profile_from_onboarding(0, &mut tx);
    /// ```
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
