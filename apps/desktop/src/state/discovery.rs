//! Discovery tab state, search jobs and resource installation.

mod demo;
mod install;
mod search;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use less_core::Loader;
use less_discovery::{ResourcePage, ResourceQuery, ResourceType};

use super::LessState;

/// Layout used to render Discovery results.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DiscoveryViewMode {
    /// Responsive card grid (3 or 4 columns).
    #[default]
    Grid,
    /// Compact single-column rows.
    List,
}

impl DiscoveryViewMode {
    /// Stable code used for toggle keys.
    pub const fn code(self) -> &'static str {
        match self {
            DiscoveryViewMode::Grid => "grid",
            DiscoveryViewMode::List => "list",
        }
    }
}

/// Creates the shared Rune image cache when the app runtime starts.
pub fn setup_image_cache(state: &mut LessState, waker: rune::Waker) {
    state.image_cache = Some(rune::ImageCache::new(waker));
}

/// Background Modrinth search request tracked by the UI state.
pub struct DiscoverySearchJob {
    /// Completed search result, filled by the worker thread.
    pub result: Arc<Mutex<Option<std::result::Result<ResourcePage, String>>>>,
}

/// Background resource installation job tracked by the UI state.
pub struct DiscoveryInstallJob {
    /// Project id being installed.
    pub project_id: String,
    /// Project title shown in logs and toasts.
    pub title: String,
    /// Instance id that receives the file.
    pub instance_id: String,
    /// Completed installation result, filled by the worker thread.
    pub result: Arc<Mutex<Option<std::result::Result<PathBuf, String>>>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DiscoveryContext {
    pub instance_id: String,
    pub loader: Loader,
    pub version: String,
}

impl LessState {
    pub(crate) fn discovery_query(&self) -> ResourceQuery {
        let instance = self.selected_instance();
        ResourceQuery {
            query: self.discovery_query.text.trim().to_string(),
            resource_type: self.discovery_type,
            sort: self.discovery_sort,
            loader: instance.map(|item| item.loader),
            game_version: instance
                .map(|item| item.version.clone())
                .filter(|version| !version.trim().is_empty()),
            page: self.discovery_page.max(1),
            page_size: super::DISCOVERY_PAGE_SIZE,
        }
    }

    pub fn set_discovery_view(&mut self, mode: DiscoveryViewMode) {
        self.discovery_view = mode;
    }

    pub(crate) fn discovery_context_now(&self) -> Option<DiscoveryContext> {
        self.selected_instance().map(|instance| DiscoveryContext {
            instance_id: instance.id.clone(),
            loader: instance.loader,
            version: instance.version.clone(),
        })
    }

    pub fn discovery_total_pages(&self) -> u32 {
        self.discovery_total_hits
            .div_ceil(super::DISCOVERY_PAGE_SIZE)
            .max(1)
    }

    pub fn discovery_is_installed(&self, project_id: &str) -> bool {
        let Some(instance) = self.selected_instance() else {
            return false;
        };
        let key = format!("{}:{project_id}", instance.id);
        self.discovery_installed.iter().any(|item| item == &key)
    }

    pub fn discovery_is_installing(&self, project_id: &str) -> bool {
        let Some(instance) = self.selected_instance() else {
            return false;
        };
        self.discovery_install_jobs
            .iter()
            .any(|job| job.project_id == project_id && job.instance_id == instance.id)
    }

    pub(crate) fn default_discovery_type(loader: Option<Loader>) -> ResourceType {
        match loader {
            Some(Loader::Vanilla) => ResourceType::Resourcepack,
            _ => ResourceType::Mod,
        }
    }
}
