//! Localized relative-time labels shared by Discovery and instances.

use less_date::{RelativeTime, RelativeUnit};

use crate::{Key, Lang, tf, tr};

/// Converts a coarse relative time into a localized phrase.
///
/// # Arguments
///
/// * `lang` - Active interface language.
/// * `relative` - Relative amount and coarse unit to translate.
///
/// # Returns
///
/// A localized phrase such as `3 days ago` or `3 ngày trước`.
///
/// # Examples
///
/// ```rust,ignore
/// let label = less_i18n::relative_time_label(Lang::En, relative);
/// ```
pub fn relative_time_label(lang: Lang, relative: RelativeTime) -> String {
    if relative.unit == RelativeUnit::Now {
        return tr(lang, Key::RelativeJustNow).to_string();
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
    tf(lang, key, &[("count", &count)])
}

/// Formats an ISO-8601 timestamp relative to the current time.
///
/// # Arguments
///
/// * `lang` - Active interface language.
/// * `timestamp` - ISO-8601 date or date-time string.
///
/// # Returns
///
/// `Some(localized phrase)` when `timestamp` parses, otherwise `None`.
///
/// # Examples
///
/// ```rust,ignore
/// let label = less_i18n::relative_timestamp_label(Lang::En, "2026-12-08");
/// ```
pub fn relative_timestamp_label(lang: Lang, timestamp: &str) -> Option<String> {
    less_date::relative_now(timestamp).map(|relative| relative_time_label(lang, relative))
}

/// Formats a persisted last-played timestamp for display.
///
/// Empty timestamps resolve to the localized never-played label. Unparseable legacy values are
/// returned unchanged so older profiles keep readable text.
///
/// # Arguments
///
/// * `lang` - Active interface language.
/// * `last_played` - Persisted ISO-8601 timestamp or legacy display text.
///
/// # Returns
///
/// A localized relative phrase, the never-played label, or the raw legacy text.
///
/// # Examples
///
/// ```rust,ignore
/// let label = less_i18n::last_played_label(Lang::Vi, "");
/// ```
pub fn last_played_label(lang: Lang, last_played: &str) -> String {
    let raw = last_played.trim();
    if raw.is_empty() || is_legacy_never_played(raw) {
        return tr(lang, Key::InstanceNeverPlayed).to_string();
    }
    relative_timestamp_label(lang, raw).unwrap_or_else(|| raw.to_string())
}

/// Checks whether persisted text is a legacy localized never-played label.
///
/// # Arguments
///
/// * `raw` - Trimmed persisted `last_played` value from older profiles.
///
/// # Returns
///
/// `true` when `raw` matches the never-played label of any supported locale.
///
/// # Examples
///
/// ```rust,ignore
/// assert!(is_legacy_never_played("Never played"));
/// ```
fn is_legacy_never_played(raw: &str) -> bool {
    Lang::ALL.iter().any(|&locale| {
        raw.eq_ignore_ascii_case(tr(locale, Key::InstanceNeverPlayed))
            || raw.to_lowercase() == tr(locale, Key::InstanceNeverPlayed).to_lowercase()
    })
}

#[cfg(test)]
#[path = "test_relative.rs"]
mod tests;
