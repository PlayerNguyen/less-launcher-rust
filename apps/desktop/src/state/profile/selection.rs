//! Active profile instance selection syncing.

use crate::state::LessState;

impl LessState {
    /// Ensures `selected_instance` points to an existing instance of the active profile.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing. Resets the selection to the first instance id, or clears it when there are no instances.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.ensure_valid_selection();
    /// ```
    pub fn ensure_valid_selection(&mut self) {
        if self
            .instances
            .iter()
            .any(|instance| instance.id == self.selected_instance)
        {
            return;
        }
        self.selected_instance = self
            .instances
            .first()
            .map(|instance| instance.id.clone())
            .unwrap_or_default();
    }

    /// Copies the active profile's instance list and selection into its per-profile map entry.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing. Validates the selection and stores the active profile's instances and selected instance id.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.sync_active_instances();
    /// ```
    pub fn sync_active_instances(&mut self) {
        self.ensure_valid_selection();
        let Some(account_id) = self
            .accounts
            .get(self.active_account)
            .map(|account| account.id.clone())
        else {
            return;
        };
        self.profile_instances
            .insert(account_id.clone(), self.instances.clone());
        self.profile_selected_instances
            .insert(account_id, self.selected_instance.clone());
    }

    /// Loads the active profile's instances and selected instance into working state.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing. Replaces the working instance list and selection from the active profile map entries, or clears them when no profile exists.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.load_active_instances();
    /// ```
    pub fn load_active_instances(&mut self) {
        let Some(account_id) = self
            .accounts
            .get(self.active_account)
            .map(|account| account.id.clone())
        else {
            self.instances.clear();
            self.selected_instance.clear();
            return;
        };
        self.instances = self
            .profile_instances
            .get(&account_id)
            .cloned()
            .unwrap_or_default();
        self.selected_instance = self
            .profile_selected_instances
            .get(&account_id)
            .cloned()
            .unwrap_or_default();
        self.ensure_valid_selection();
    }

}
