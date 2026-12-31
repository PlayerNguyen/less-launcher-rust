//! Installed-resource action dropdown state.

use rune::Tx;

use crate::state::LessState;

impl LessState {
    /// Toggles the installed-resource action menu for a project.
    /// # Arguments
    /// * `project_id` - Project id whose action menu should toggle.
    /// * `tx` - Rune transaction used to arm timer wake-ups.
    /// # Returns
    /// Nothing is returned; the menu id and competing dropdown flags are updated.
    /// # Examples
    /// ```rust,ignore
    /// state.toggle_discovery_installed_menu("sodium", &mut tx);
    /// ```
    pub fn toggle_discovery_installed_menu(&mut self, project_id: &str, tx: &mut Tx) {
        self.discovery_provider_open = false;
        self.discovery_sort_open = false;
        self.discovery_installed_menu = if self.discovery_installed_menu.as_deref() == Some(project_id)
        {
            None
        } else {
            Some(project_id.to_string())
        };
        self.arm_timers(tx);
    }

    /// Closes the installed-resource action menu.
    /// # Arguments
    /// No arguments.
    /// # Returns
    /// Nothing is returned; the menu id is cleared.
    /// # Examples
    /// ```rust,ignore
    /// state.close_discovery_installed_menu();
    /// ```
    pub fn close_discovery_installed_menu(&mut self) {
        self.discovery_installed_menu = None;
    }
}
