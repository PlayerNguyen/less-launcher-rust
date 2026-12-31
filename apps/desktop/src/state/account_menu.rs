//! Sidebar account dropdown menu state.

use super::LessState;

impl LessState {
    /// Toggles the sidebar account dropdown, closing other menus when it opens.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing is returned; `sidebar_account_menu_open` is inverted and instance menus are closed when it opens.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.toggle_sidebar_account_menu();
    /// assert!(state.sidebar_account_menu_open);
    /// ```
    pub fn toggle_sidebar_account_menu(&mut self) {
        self.sidebar_account_menu_open = !self.sidebar_account_menu_open;
        if self.sidebar_account_menu_open {
            self.instance_actions_menu = None;
            self.instance_menu_open = false;
        }
    }

    /// Closes the sidebar account dropdown menu.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing is returned; `sidebar_account_menu_open` is set to `false`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.close_sidebar_account_menu();
    /// assert!(!state.sidebar_account_menu_open);
    /// ```
    pub fn close_sidebar_account_menu(&mut self) {
        self.sidebar_account_menu_open = false;
    }
}
