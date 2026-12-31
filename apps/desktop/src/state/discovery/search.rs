//! Discovery search actions and request launching.

mod poll;

use std::sync::{Arc, Mutex};

use less_discovery::{MODRINTH_API_BASE, ModrinthClient, ResourcePage, ResourceProvider};
use rune::Tx;

use super::DiscoverySearchJob;
use crate::state::LessState;

/// Debounce applied to real search text changes before querying the provider.
const QUERY_DEBOUNCE_SECS: f64 = 0.35;

impl LessState {
    pub fn set_discovery_provider(&mut self, provider: ResourceProvider, tx: &mut Tx) {
        self.discovery_provider_open = false;
        self.discovery_sort_open = false;
        if self.discovery_provider == provider {
            return;
        }
        self.discovery_provider = provider;
        self.reload_discovery(true, tx);
    }

    pub fn set_discovery_type(&mut self, resource_type: less_discovery::ResourceType, tx: &mut Tx) {
        if self.discovery_type == resource_type {
            return;
        }
        self.discovery_type = resource_type;
        self.reload_discovery(true, tx);
    }

    pub fn set_discovery_sort(&mut self, sort: less_discovery::ResourceSort, tx: &mut Tx) {
        self.discovery_sort_open = false;
        if self.discovery_sort == sort {
            return;
        }
        self.discovery_sort = sort;
        self.reload_discovery(true, tx);
    }

    pub fn set_discovery_page(&mut self, page: u32, tx: &mut Tx) {
        let page = page.clamp(1, self.discovery_total_pages());
        if page == self.discovery_page && self.discovery_loaded {
            return;
        }
        self.discovery_page = page;
        self.reload_discovery(false, tx);
    }

    pub fn retry_discovery(&mut self, tx: &mut Tx) {
        self.reload_discovery(false, tx);
    }

    pub(crate) fn reload_discovery(&mut self, reset_page: bool, tx: &mut Tx) {
        if reset_page {
            self.discovery_page = 1;
        }
        self.discovery_query_pending_since = None;
        self.discovery_error = None;
        self.discovery_results.clear();
        self.discovery_total_hits = 0;
        self.discovery_loaded = false;
        self.discovery_job = None;
        self.start_discovery_search(tx);
        self.arm_timers(tx);
    }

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
        std::thread::spawn(move || {
            let client = ModrinthClient::with_base_url(base);
            let result = client.search(&query).map_err(|error| error.to_string());
            if let Ok(mut guard) = worker_slot.lock() {
                *guard = Some(result);
            }
        });
        self.discovery_job = Some(DiscoverySearchJob { result: slot });
    }

    pub(super) fn apply_discovery_page(&mut self, page: ResourcePage) {
        self.discovery_results = page.projects;
        self.discovery_total_hits = page.total_hits;
        self.discovery_page = page.page.max(1);
        self.discovery_error = None;
        self.discovery_loaded = true;
    }
}
