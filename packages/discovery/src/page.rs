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
/// Creates an empty resource search page.
/// # Arguments
/// * `page` - One-based page number.
/// * `page_size` - Input value.
/// # Returns
/// An empty `ResourcePage` with normalized page values.
/// # Examples
/// ```rust,ignore
/// let _ = empty(page, page_size);
/// ```
    pub fn empty(page: u32, page_size: u32) -> Self {
        ResourcePage {
            projects: Vec::new(),
            page: page.max(1),
            page_size: page_size.max(1),
            total_hits: 0,
        }
    }

/// Returns the total number of result pages.
/// # Arguments
/// No arguments.
/// # Returns
/// At least one page for any result count.
/// # Examples
/// ```rust,ignore
/// let _ = value.total_pages();
/// ```
    pub fn total_pages(&self) -> u32 {
        self.total_hits.div_ceil(self.page_size.max(1)).max(1)
    }
}
