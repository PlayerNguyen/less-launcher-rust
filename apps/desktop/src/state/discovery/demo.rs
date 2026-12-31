//! Deterministic demo resource catalogue used by snapshots and in-memory states.

mod content;
mod mods;
mod support;

use less_discovery::{ResourcePage, ResourceQuery, ResourceSort, ResourceType};

/// Runs an in-memory demo resource search for snapshots and tests.
/// # Arguments
/// * `query` - Resource search query.
/// # Returns
/// A filtered, sorted and paginated demo resource page.
/// # Examples
/// ```rust,ignore
/// let _ = search(query);
/// ```
pub(super) fn search(query: &ResourceQuery) -> ResourcePage {
    let mut all = match query.resource_type {
        ResourceType::Mod => mods::projects(),
        other => content::projects(other),
    };
    if let Some(version) = query
        .game_version
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        all.retain(|project| project.supports_version(version));
    }
    let needle = query.query.trim().to_lowercase();
    if !needle.is_empty() {
        all.retain(|project| {
            project.title.to_lowercase().contains(&needle)
                || project.description.to_lowercase().contains(&needle)
                || project.author.to_lowercase().contains(&needle)
        });
    }
    match query.sort {
        ResourceSort::Relevance => {}
        ResourceSort::Downloads => all.sort_by(|left, right| right.downloads.cmp(&left.downloads)),
        ResourceSort::DatePublished => {
            all.sort_by(|left, right| right.date_created.cmp(&left.date_created))
        }
        ResourceSort::DateUpdated => {
            all.sort_by(|left, right| right.date_modified.cmp(&left.date_modified))
        }
    }
    let total_hits = all.len() as u32;
    let page_size = query.page_size.max(1);
    let page = query.page.max(1);
    let start = (page - 1).saturating_mul(page_size) as usize;
    let projects = all
        .into_iter()
        .skip(start)
        .take(page_size as usize)
        .collect();
    ResourcePage {
        projects,
        page,
        page_size,
        total_hits,
    }
}
