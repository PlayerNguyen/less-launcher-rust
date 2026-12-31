//! Discovery tab state, search jobs and resource installation.

mod demo;
mod install;
mod search;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use less_core::Loader;
use less_discovery::ResourcePage;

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
/// Returns the stable code used for view mode toggle keys.
/// # Arguments
/// No arguments.
/// # Returns
/// Either `grid` or `list`.
/// # Examples
/// ```rust,ignore
/// let _ = code();
/// ```
    pub const fn code(self) -> &'static str {
        match self {
            DiscoveryViewMode::Grid => "grid",
            DiscoveryViewMode::List => "list",
        }
    }
}

/// Creates the shared Rune image cache when the app runtime starts.
/// # Arguments
/// * `state` - Mutable launcher state.
/// * `waker` - Input value.
/// # Returns
/// Nothing is returned; `state.image_cache` is initialized.
/// # Examples
/// ```rust,ignore
/// let _ = setup_image_cache(state, waker);
/// ```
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

mod access;
