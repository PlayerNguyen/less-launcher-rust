//! Discovery resource detail navigation.

use less_discovery::ResourceProject;
use rune::Tx;

use crate::state::LessState;

impl LessState {
    /// Opens the Discovery detail view for a resource project and scrolls to the top.
    /// # Arguments
    /// * `project` - Resource project to show in the detail view.
    /// * `tx` - Rune transaction used to scroll the content area back to the top.
    /// # Returns
    /// Nothing is returned; the detail state is set and open dropdowns are closed.
    /// # Examples
    /// ```rust,ignore
    /// state.open_discovery_detail(&project, &mut tx);
    /// ```
    pub fn open_discovery_detail(&mut self, project: &ResourceProject, tx: &mut Tx) {
        self.discovery_detail = Some(project.clone());
        self.discovery_detail_image = 0;
        self.discovery_provider_open = false;
        self.discovery_sort_open = false;
        tx.scroll_to_y("content-scroll", 0.0);
    }

    /// Closes the Discovery detail view and returns to the discovery results.
    /// # Arguments
    /// * `tx` - Rune transaction used to restore the content scroll position.
    /// # Returns
    /// Nothing is returned; the detail state is cleared.
    /// # Examples
    /// ```rust,ignore
    /// state.back_from_discovery_detail(&mut tx);
    /// ```
    pub fn back_from_discovery_detail(&mut self, tx: &mut Tx) {
        self.discovery_detail = None;
        self.discovery_installed_menu = None;
        self.discovery_detail_image = 0;
        tx.scroll_to_y("content-scroll", 0.0);
    }

    /// Selects one gallery image in the open Discovery detail view.
    /// # Arguments
    /// * `index` - Zero-based gallery image index; clamped to the available images.
    /// # Returns
    /// Nothing is returned; the active detail image index is updated.
    /// # Examples
    /// ```rust,ignore
    /// state.select_discovery_detail_image(1);
    /// ```
    pub fn select_discovery_detail_image(&mut self, index: usize) {
        let count = self
            .discovery_detail
            .as_ref()
            .map(|project| project.gallery_urls.len().max(usize::from(project.cover_url.is_some())))
            .unwrap_or(0);
        if count > 0 {
            self.discovery_detail_image = index.min(count - 1);
        }
    }
}
