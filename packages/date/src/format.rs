use crate::relative::now_unix;

/// Formats Unix seconds as a UTC ISO-8601 date-time string.
///
/// # Arguments
///
/// * `timestamp` - Seconds since the Unix epoch; negative values are supported.
///
/// # Returns
///
/// A string in the form `YYYY-MM-DDTHH:MM:SSZ` that [`crate::parse_unix`] can parse back.
///
/// # Examples
///
/// ```rust
/// assert_eq!(less_date::format_unix(0), "1970-01-01T00:00:00Z");
/// ```
pub fn format_unix(timestamp: i64) -> String {
    let days = timestamp.div_euclid(86_400);
    let secs = timestamp.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let hour = secs / 3_600;
    let minute = (secs % 3_600) / 60;
    let second = secs % 60;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

/// Returns the current UTC time as an ISO-8601 date-time string.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// The current UTC time formatted as `YYYY-MM-DDTHH:MM:SSZ`.
///
/// # Examples
///
/// ```rust
/// assert!(less_date::now_iso().ends_with('Z'));
/// ```
pub fn now_iso() -> String {
    format_unix(now_unix())
}

/// Converts days since the Unix epoch into a proleptic Gregorian calendar date.
///
/// # Arguments
///
/// * `days` - Days since 1970-01-01, negative before the epoch.
///
/// # Returns
///
/// A `(year, month, day)` tuple for the supplied day count.
///
/// # Examples
///
/// ```rust,ignore
/// assert_eq!(civil_from_days(0), (1970, 1, 1));
/// ```
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (year + i64::from(month <= 2), month as u32, day as u32)
}
