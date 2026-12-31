//! Value summaries for the Discovery detail information card.

use less_discovery::{KNOWN_LOADERS, ResourceProject, loader_label};
use less_i18n::{self as i18n, Key, Lang};

/// Formats the supported Minecraft versions summary shown in the detail card.
/// # Arguments
/// * `lang` - Active interface language.
/// * `project` - Resource project being displayed.
/// # Returns
/// A comma-separated list of versions or the localized all-versions label.
/// # Examples
/// ```rust,ignore
/// let _ = versions_summary(lang, project);
/// ```
pub(super) fn versions_summary(lang: Lang, project: &ResourceProject) -> String {
    if project.versions.is_empty() {
        return i18n::tr(lang, Key::DiscoverDetailAllVersions).to_string();
    }
    let mut joined = project
        .versions
        .iter()
        .take(12)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    if project.versions.len() > 12 {
        joined.push('…');
    }
    joined
}

/// Formats the loader and category ids into a readable summary.
/// # Arguments
/// * `project` - Resource project being displayed.
/// # Returns
/// A comma-separated category list or an em dash when empty.
/// # Examples
/// ```rust,ignore
/// let _ = categories_summary(project);
/// ```
pub(super) fn categories_summary(project: &ResourceProject) -> String {
    if project.categories.is_empty() {
        return "—".to_string();
    }
    project
        .categories
        .iter()
        .map(|id| {
            if KNOWN_LOADERS.contains(&id.as_str()) {
                loader_label(id).to_string()
            } else {
                id.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}
