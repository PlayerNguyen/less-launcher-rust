//! Localized relative date labels for Discovery resources.

use less_discovery::ResourceProject;
use less_i18n::{self as i18n, Lang};

/// Formats the localized relative updated time for a resource project.
/// # Arguments
/// * `lang` - Active interface language.
/// * `project` - Resource project being rendered.
/// # Returns
/// A localized relative phrase such as `3 days ago`, or the short date as fallback.
/// # Examples
/// ```rust,ignore
/// let _ = relative_updated(lang, project);
/// ```
pub(super) fn relative_updated(lang: Lang, project: &ResourceProject) -> String {
    let raw = if project.date_modified.trim().is_empty() {
        project.date_created.as_str()
    } else {
        project.date_modified.as_str()
    };
    match less_date::relative_now(raw) {
        Some(relative) => i18n::relative_time_label(lang, relative),
        None => project.updated_date().to_string(),
    }
}
