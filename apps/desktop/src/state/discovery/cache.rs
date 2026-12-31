//! Persistent cache paths and cached Modrinth HTTP client construction.

use std::path::PathBuf;

use less_discovery::ModrinthClient;
use less_http_client::HttpClient;

use crate::state::LessState;

impl LessState {
    /// Resolves the root directory for persistent on-disk caches.
    /// # Arguments
    /// No arguments.
    /// # Returns
    /// `Some(<root>/cache)` when a root is configured or resolved outside unit tests, otherwise
    /// `None` so unit tests avoid touching the real user cache.
    /// # Examples
    /// ```rust,ignore
    /// let cache = state.disk_cache_root();
    /// ```
    pub(crate) fn disk_cache_root(&self) -> Option<PathBuf> {
        if let Some(root) = &self.launch_data_root {
            return Some(root.join("cache"));
        }
        if cfg!(test) {
            return None;
        }
        self.app_data_root().ok().map(|root| root.join("cache"))
    }
}

/// Builds a Modrinth client backed by the persistent HTTP cache when available.
/// # Arguments
/// * `base` - Modrinth API base URL.
/// * `cache_root` - Optional cache directory root from [`LessState::disk_cache_root`].
/// # Returns
/// A configured [`ModrinthClient`] using disk caching or the in-memory HTTP cache.
/// # Examples
/// ```rust,ignore
/// let client = modrinth_client(base, cache_root);
/// ```
pub(super) fn modrinth_client(base: String, cache_root: Option<PathBuf>) -> ModrinthClient {
    let http = match cache_root {
        Some(root) => HttpClient::with_cache_dir(root.join("http")),
        None => HttpClient::new(),
    };
    ModrinthClient::with_client(http, base)
}
