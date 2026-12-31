/// Parses a UTC ISO-8601 date or date-time string into Unix seconds.
/// # Arguments
/// * `input` - Date (`YYYY-MM-DD`) or date-time (`YYYY-MM-DDTHH:MM:SSZ`).
/// # Returns
/// Seconds since the Unix epoch, or `None` when the input is invalid.
/// # Examples
/// ```rust
/// assert_eq!(less_date::parse_unix("1970-01-01"), Some(0));
/// ```
pub fn parse_unix(input: &str) -> Option<i64> {
    let bytes = input.trim().as_bytes();
    if bytes.len() < 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let year = digits(bytes, 0, 4)?;
    let month = digits(bytes, 5, 7)?;
    let day = digits(bytes, 8, 10)?;
    if !(1..=12).contains(&month) || day < 1 || day > days_in_month(year, month) {
        return None;
    }
    let mut seconds = days_from_civil(year, month, day) * 86_400;
    if bytes.len() > 10 {
        if bytes[10] != b'T' && bytes[10] != b' ' || bytes.len() < 19 {
            return None;
        }
        let hour = digits(bytes, 11, 13)?;
        let minute = digits(bytes, 14, 16)?;
        let second = digits(bytes, 17, 19)?;
        if hour > 23 || minute > 59 || second > 59 {
            return None;
        }
        seconds += hour * 3_600 + minute * 60 + second;
    }
    Some(seconds)
}

/// Parses a fixed-width ASCII decimal field from bytes.
/// # Arguments
/// * `bytes` - Input byte slice.
/// * `start` - Inclusive start offset.
/// * `end` - Exclusive end offset.
/// # Returns
/// The parsed number, or `None` when the slice contains non-digits.
/// # Examples
/// ```rust,ignore
/// assert_eq!(digits(b"2026-12", 0, 4), Some(2026));
/// ```
fn digits(bytes: &[u8], start: usize, end: usize) -> Option<i64> {
    let slice = bytes.get(start..end)?;
    let mut value = 0i64;
    for byte in slice {
        if !byte.is_ascii_digit() {
            return None;
        }
        value = value * 10 + i64::from(byte - b'0');
    }
    Some(value)
}

/// Converts a civil calendar date to days since the Unix epoch.
/// # Arguments
/// * `year` - Proleptic Gregorian year.
/// * `month` - Month in the range `1..=12`.
/// * `day` - Day of month in the range `1..=31`.
/// # Returns
/// Days since 1970-01-01, negative before the epoch.
/// # Examples
/// ```rust,ignore
/// assert_eq!(days_from_civil(1970, 1, 1), 0);
/// ```
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = year - i64::from(month <= 2);
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let yoe = year - era * 400;
    let mp = month + if month > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Returns the number of days in a month for a proleptic Gregorian date.
/// # Arguments
/// * `year` - Year used for leap-year checks.
/// * `month` - Month in the range `1..=12`.
/// # Returns
/// The number of days in that month.
/// # Examples
/// ```rust,ignore
/// assert_eq!(days_in_month(2024, 2), 29);
/// ```
fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        _ => 0,
    }
}
