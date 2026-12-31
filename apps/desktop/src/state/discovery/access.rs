//! State accessors for Discovery queries and install status.

use less_core::Loader;
use less_discovery::{ResourceQuery, ResourceType};

use super::{DiscoveryContext, DiscoveryViewMode};
use crate::state::LessState;

impl LessState {
/// Builds the current Discovery resource query from state and selected instance.
/// # Arguments
/// No arguments.
/// # Returns
/// A `ResourceQuery` for the active filters and page.
/// # Examples
/// ```rust,ignore
/// let _ = value.discovery_query();
/// ```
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
            page_size: crate::state::DISCOVERY_PAGE_SIZE,
        }
    }

/// Switches the Discovery results between grid and list layouts.
/// # Arguments
/// * `ode` - Input value.
/// # Returns
/// Nothing is returned; the view mode field is updated.
/// # Examples
/// ```rust,ignore
/// let _ = value.set_discovery_view(/* value */);
/// ```
    pub fn set_discovery_view(&mut self, mode: DiscoveryViewMode) {
        self.discovery_view = mode;
    }

/// Captures the selected instance context for adaptive Discovery queries.
/// # Arguments
/// No arguments.
/// # Returns
/// The instance id, loader and version, or `None` when no instance exists.
/// # Examples
/// ```rust,ignore
/// let _ = value.discovery_context_now();
/// ```
    pub(crate) fn discovery_context_now(&self) -> Option<DiscoveryContext> {
        self.selected_instance().map(|instance| DiscoveryContext {
            instance_id: instance.id.clone(),
            loader: instance.loader,
            version: instance.version.clone(),
        })
    }

/// Returns the number of Discovery result pages for the current total.
/// # Arguments
/// No arguments.
/// # Returns
/// At least one page for the current page size.
/// # Examples
/// ```rust,ignore
/// let _ = value.discovery_total_pages();
/// ```
    pub fn discovery_total_pages(&self) -> u32 {
        self.discovery_total_hits
            .div_ceil(crate::state::DISCOVERY_PAGE_SIZE)
            .max(1)
    }

/// Checks whether a project is marked installed for the selected instance.
/// # Arguments
/// * `project_id` - Resource project identifier.
/// # Returns
/// `true` when the current instance has the project installed in this session.
/// # Examples
/// ```rust,ignore
/// let _ = value.discovery_is_installed(/* value */);
/// ```
    pub fn discovery_is_installed(&self, project_id: &str) -> bool {
        let project = self
            .discovery_results
            .iter()
            .find(|project| project.id == project_id)
            .or_else(|| {
                self.discovery_detail
                    .as_ref()
                    .filter(|project| project.id == project_id)
            });
        if let Some(project) = project {
            return self.discovery_project_installed(project);
        }
        let Some(instance) = self.selected_instance() else {
            return false;
        };
        let key = format!("{}:{project_id}", instance.id);
        self.discovery_installed.iter().any(|item| item == &key)
    }

/// Checks whether a project has an active install job for the selected instance.
/// # Arguments
/// * `project_id` - Resource project identifier.
/// # Returns
/// `true` when an install worker is running for that project.
/// # Examples
/// ```rust,ignore
/// let _ = value.discovery_is_installing(/* value */);
/// ```
    pub fn discovery_is_installing(&self, project_id: &str) -> bool {
        let Some(instance) = self.selected_instance() else {
            return false;
        };
        self.discovery_install_jobs
            .iter()
            .any(|job| job.project_id == project_id && job.instance_id == instance.id)
    }

/// Chooses the default resource type for an instance loader.
/// # Arguments
/// * `loader` - Mod loader filter, when applicable.
/// # Returns
/// Resource packs for vanilla instances, otherwise mods.
/// # Examples
/// ```rust,ignore
/// let _ = default_discovery_type(loader);
/// ```
    pub(crate) fn default_discovery_type(loader: Option<Loader>) -> ResourceType {
        match loader {
            Some(Loader::Vanilla) => ResourceType::Resourcepack,
            _ => ResourceType::Mod,
        }
    }
}
