//! Paged resource search results.

use crate::ResourceProject;

/// One page of resource search results.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourcePage {
    /// Resources on the current page.
    pub projects: Vec<ResourceProject>,
    /// 1-based page number.
    pub page: u32,
    /// Requested page size.
    pub page_size: u32,
    /// Total matching resources reported by the provider.
    pub total_hits: u32,
}

impl ResourcePage {
    /// Empty page used before results load or when nothing matches.
    pub fn empty(page: u32, page_size: u32) -> Self {
        ResourcePage {
            projects: Vec::new(),
            page: page.max(1),
            page_size: page_size.max(1),
            total_hits: 0,
        }
    }

    /// Total number of result pages (at least 1).
    pub fn total_pages(&self) -> u32 {
        self.total_hits.div_ceil(self.page_size.max(1)).max(1)
    }
}
