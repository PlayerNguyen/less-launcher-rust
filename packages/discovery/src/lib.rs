#![warn(missing_docs)]

//! Resource discovery models and the Modrinth API client for Less Launcher.
//!
//! The crate is UI-agnostic and blocking: callers build a [`ResourceQuery`], search through the
//! configured provider and download compatible files from a worker thread.

mod install;
mod modrinth;
mod page;
mod project;
mod provider;
mod query;
mod resource_type;
mod sort;
mod version;

pub use install::download_resource_file;
pub use modrinth::{MODRINTH_API_BASE, ModrinthClient, modrinth_search_url};
pub use page::ResourcePage;
pub use project::{
    KNOWN_LOADERS, ResourceProject, format_count, loader_from_id, loader_id, loader_label,
};
pub use provider::ResourceProvider;
pub use query::{DEFAULT_PAGE_SIZE, ResourceQuery};
pub use resource_type::ResourceType;
pub use sort::ResourceSort;
pub use version::{ProjectVersion, ResourceFile};

#[cfg(test)]
#[path = "test_lib.rs"]
mod tests;
