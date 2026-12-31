//! User actions that update Discovery filters and reload results.

use less_discovery::ResourceProvider;
use rune::Tx;

use crate::state::LessState;

impl LessState {
/// Switches the Discovery provider and reloads results from page one.
/// # Arguments
/// * `provider` - Selected resource provider.
/// * `x` - Input value.
/// # Returns
/// Nothing is returned; provider state and overlays are updated.
/// # Examples
/// ```rust,ignore
/// let _ = value.set_discovery_provider(/* value */, /* value */);
/// ```
    pub fn set_discovery_provider(&mut self, provider: ResourceProvider, tx: &mut Tx) {
        self.discovery_provider_open = false;
        self.discovery_sort_open = false;
        if self.discovery_provider == provider {
            return;
        }
        self.discovery_provider = provider;
        self.reload_discovery(true, tx);
    }

/// Switches the resource type filter and reloads results from page one.
/// # Arguments
/// * `resource_type` - Selected resource type.
/// * `x` - Input value.
/// # Returns
/// Nothing is returned; type and search state are updated.
/// # Examples
/// ```rust,ignore
/// let _ = value.set_discovery_type(/* value */, /* value */);
/// ```
    pub fn set_discovery_type(&mut self, resource_type: less_discovery::ResourceType, tx: &mut Tx) {
        if self.discovery_type == resource_type {
            return;
        }
        self.discovery_type = resource_type;
        self.reload_discovery(true, tx);
    }

/// Switches the result sort order and reloads results from page one.
/// # Arguments
/// * `sort` - Selected sort order.
/// * `x` - Input value.
/// # Returns
/// Nothing is returned; sort state and overlays are updated.
/// # Examples
/// ```rust,ignore
/// let _ = value.set_discovery_sort(/* value */, /* value */);
/// ```
    pub fn set_discovery_sort(&mut self, sort: less_discovery::ResourceSort, tx: &mut Tx) {
        self.discovery_sort_open = false;
        if self.discovery_sort == sort {
            return;
        }
        self.discovery_sort = sort;
        self.reload_discovery(true, tx);
    }

/// Navigates to a clamped result page and reloads it.
/// # Arguments
/// * `page` - One-based page number.
/// * `x` - Input value.
/// # Returns
/// Nothing is returned; page state and search results are updated.
/// # Examples
/// ```rust,ignore
/// let _ = value.set_discovery_page(/* value */, /* value */);
/// ```
    pub fn set_discovery_page(&mut self, page: u32, tx: &mut Tx) {
        let page = page.clamp(1, self.discovery_total_pages());
        if page == self.discovery_page && self.discovery_loaded {
            return;
        }
        self.discovery_page = page;
        self.reload_discovery(false, tx);
        tx.scroll_to_y("content-scroll", 0.0);
    }

/// Retries the last Discovery search against the current filters.
/// # Arguments
/// * `x` - Input value.
/// # Returns
/// Nothing is returned; a fresh search is started.
/// # Examples
/// ```rust,ignore
/// let _ = value.retry_discovery(/* value */);
/// ```
    pub fn retry_discovery(&mut self, tx: &mut Tx) {
        self.reload_discovery(false, tx);
    }
}
