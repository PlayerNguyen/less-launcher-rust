use std::time::{SystemTime, UNIX_EPOCH};

use crate::parse::parse_unix;

/// Coarse unit for a relative timestamp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelativeUnit {
    /// Less than a minute ago.
    Now,
    /// Whole minutes ago.
    Minute,
    /// Whole hours ago.
    Hour,
    /// Whole days ago.
    Day,
    /// Whole months ago.
    Month,
    /// Whole years ago.
    Year,
}

/// A relative timestamp expressed as an amount and a coarse unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RelativeTime {
    /// Number of units elapsed, or zero for [`RelativeUnit::Now`].
    pub amount: u64,
    /// Coarse unit of `amount`.
    pub unit: RelativeUnit,
}

/// Returns the current UTC Unix timestamp in seconds.
/// # Arguments
/// No arguments.
/// # Returns
/// Seconds since the Unix epoch, or `0` when the clock is before it.
/// # Examples
/// ```rust
/// assert!(less_date::now_unix() > 0);
/// ```
pub fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

/// Computes the relative age of an ISO-8601 timestamp against a Unix timestamp.
/// # Arguments
/// * `input` - Date or date-time string to compare.
/// * `now` - Current UTC Unix timestamp in seconds.
/// # Returns
/// The coarse relative time, or `None` when `input` cannot be parsed.
/// # Examples
/// ```rust
/// let rel = less_date::relative_since("2026-12-08", 1_796_947_200).unwrap();
/// assert_eq!((rel.unit, rel.amount), (less_date::RelativeUnit::Day, 3));
/// ```
pub fn relative_since(input: &str, now: i64) -> Option<RelativeTime> {
    let then = parse_unix(input)?;
    Some(relative_seconds(now - then))
}

/// Computes the relative age of an ISO-8601 timestamp against the current time.
/// # Arguments
/// * `input` - Date or date-time string to compare with the system clock.
/// # Returns
/// The coarse relative time, or `None` when `input` cannot be parsed.
/// # Examples
/// ```rust
/// assert!(less_date::relative_now("1970-01-01").is_some());
/// ```
pub fn relative_now(input: &str) -> Option<RelativeTime> {
    relative_since(input, now_unix())
}

/// Converts an elapsed second count into a coarse relative time.
/// # Arguments
/// * `elapsed` - Seconds since the timestamp; negative values are treated as zero.
/// # Returns
/// The coarse relative time rounded down to the largest fitting unit.
/// # Examples
/// ```rust
/// let rel = less_date::relative_seconds(3 * 86_400);
/// assert_eq!((rel.unit, rel.amount), (less_date::RelativeUnit::Day, 3));
/// ```
pub fn relative_seconds(elapsed: i64) -> RelativeTime {
    let seconds = elapsed.max(0) as u64;
    let make = |amount: u64, unit: RelativeUnit| RelativeTime { amount, unit };
    if seconds < 60 {
        make(0, RelativeUnit::Now)
    } else if seconds < 3_600 {
        make(seconds / 60, RelativeUnit::Minute)
    } else if seconds < 86_400 {
        make(seconds / 3_600, RelativeUnit::Hour)
    } else if seconds < 30 * 86_400 {
        make(seconds / 86_400, RelativeUnit::Day)
    } else if seconds < 365 * 86_400 {
        make((seconds / (30 * 86_400)).max(1), RelativeUnit::Month)
    } else {
        make((seconds / (365 * 86_400)).max(1), RelativeUnit::Year)
    }
}
