//! Localized relative date labels for Discovery resources.

use less_date::{RelativeTime, RelativeUnit};
use less_discovery::ResourceProject;
use less_i18n::{self as i18n, Key, Lang};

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
        Some(relative) => format_relative(lang, relative),
        None => project.updated_date().to_string(),
    }
}

/// Converts a coarse relative time into a localized phrase.
/// # Arguments
/// * `lang` - Active interface language.
/// * `relative` - Relative amount and unit to translate.
/// # Returns
/// A localized phrase such as `3 days ago` or `vừa xong`.
/// # Examples
/// ```rust,ignore
/// let _ = format_relative(lang, relative);
/// ```
pub(super) fn format_relative(lang: Lang, relative: RelativeTime) -> String {
    if relative.unit == RelativeUnit::Now {
        return i18n::tr(lang, Key::RelativeJustNow).to_string();
    }
    let count = relative.amount.to_string();
    let key = match (relative.unit, relative.amount == 1) {
        (RelativeUnit::Now, _) => Key::RelativeJustNow,
        (RelativeUnit::Minute, true) => Key::RelativeMinuteAgo,
        (RelativeUnit::Minute, false) => Key::RelativeMinutesAgo,
        (RelativeUnit::Hour, true) => Key::RelativeHourAgo,
        (RelativeUnit::Hour, false) => Key::RelativeHoursAgo,
        (RelativeUnit::Day, true) => Key::RelativeDayAgo,
        (RelativeUnit::Day, false) => Key::RelativeDaysAgo,
        (RelativeUnit::Month, true) => Key::RelativeMonthAgo,
        (RelativeUnit::Month, false) => Key::RelativeMonthsAgo,
        (RelativeUnit::Year, true) => Key::RelativeYearAgo,
        (RelativeUnit::Year, false) => Key::RelativeYearsAgo,
    };
    i18n::tf(lang, key, &[("count", &count)])
}
