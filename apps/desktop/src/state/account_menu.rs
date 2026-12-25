//! Sidebar account dropdown menu state.

use super::LessState;

impl LessState {
    pub fn toggle_sidebar_account_menu(&mut self) {
        self.sidebar_account_menu_open = !self.sidebar_account_menu_open;
        if self.sidebar_account_menu_open {
            self.instance_actions_menu = None;
            self.instance_menu_open = false;
        }
    }

    pub fn close_sidebar_account_menu(&mut self) {
        self.sidebar_account_menu_open = false;
    }
}
