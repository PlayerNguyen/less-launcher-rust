//! Discovery search actions and request launching.

mod actions;
mod poll;

use std::sync::{Arc, Mutex};

use less_discovery::{MODRINTH_API_BASE, ResourcePage};
use rune::Tx;

use super::DiscoverySearchJob;
use crate::state::LessState;

/// Debounce applied to real search text changes before querying the provider.
const QUERY_DEBOUNCE_SECS: f64 = 0.35;

impl LessState {
/// Clears current results and starts a fresh Discovery search.
/// # Arguments
/// * `reset_page` - Whether navigation returns to the first page.
/// * `x` - Input value.
/// # Returns
/// Nothing is returned; search state, job and timers are updated.
/// # Examples
/// ```rust,ignore
/// let _ = value.reload_discovery(/* value */, /* value */);
/// ```
    pub(crate) fn reload_discovery(&mut self, reset_page: bool, tx: &mut Tx) {
        if reset_page {
            self.discovery_page = 1;
        }
        self.discovery_query_pending_since = None;
        self.discovery_error = None;
        self.discovery_detail = None;
        self.discovery_installed_menu = None;
        self.discovery_results.clear();
        self.discovery_total_hits = 0;
        self.discovery_loaded = false;
        self.discovery_job = None;
        self.start_discovery_search(tx);
        self.arm_timers(tx);
    }

/// Starts a demo or background Modrinth search for the current query.
/// # Arguments
/// * `_tx` - Input value.
/// # Returns
/// Nothing is returned; results or a worker job are stored.
/// # Examples
/// ```rust,ignore
/// let _ = value.start_discovery_search(/* value */);
/// ```
    fn start_discovery_search(&mut self, _tx: &mut Tx) {
        let query = self.discovery_query();
        self.discovery_applied_query = query.query.clone();
        self.discovery_page = query.page.max(1);
        self.discovery_error = None;
        if !self.discovery_provider.is_available() || self.selected_instance().is_none() {
            self.discovery_results.clear();
            self.discovery_total_hits = 0;
            self.discovery_loaded = true;
            self.discovery_job = None;
            return;
        }
        if !self.real_discovery {
            let page = super::demo::search(&query);
            self.apply_discovery_page(page);
            return;
        }
        let slot: Arc<Mutex<Option<std::result::Result<ResourcePage, String>>>> =
            Arc::new(Mutex::new(None));
        let worker_slot = slot.clone();
        let base = self
            .discovery_api_base
            .clone()
            .unwrap_or_else(|| MODRINTH_API_BASE.to_string());
        let cache_root = self.disk_cache_root();
        std::thread::spawn(move || {
            let client = super::cache::modrinth_client(base, cache_root);
            let result = client.search(&query).map_err(|error| error.to_string());
            if let Ok(mut guard) = worker_slot.lock() {
                *guard = Some(result);
            }
        });
        self.discovery_job = Some(DiscoverySearchJob { result: slot });
    }

/// Stores a completed resource page in state.
/// # Arguments
/// * `page` - One-based page number.
/// # Returns
/// Nothing is returned; results, totals, page and loading flags are updated.
/// # Examples
/// ```rust,ignore
/// let _ = value.apply_discovery_page(/* value */);
/// ```
    pub(super) fn apply_discovery_page(&mut self, page: ResourcePage) {
        self.discovery_results = page.projects;
        self.discovery_total_hits = page.total_hits;
        self.discovery_page = page.page.max(1);
        self.discovery_error = None;
        self.discovery_loaded = true;
    }
}
