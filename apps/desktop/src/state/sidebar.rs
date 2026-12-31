//! Sidebar state actions and persistence.

use crate::state::LessState;

impl LessState {
    /// Toggles compact sidebar mode and persists the new state.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing is returned; `sidebar_compact` is inverted, copied into the launcher config,
    /// and saved through the attached config store when present.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.toggle_sidebar_compact();
    /// ```
    pub fn toggle_sidebar_compact(&mut self) {
        self.sidebar_compact = !self.sidebar_compact;
        self.app_config.sidebar_compact = self.sidebar_compact;
        self.save_app_config();
    }
}
