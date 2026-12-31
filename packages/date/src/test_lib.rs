use super::*;

#[test]
fn parses_iso_dates_and_rejects_invalid_input() {
    assert_eq!(parse_unix("1970-01-01"), Some(0));
    assert_eq!(parse_unix("1970-01-02T00:00:00Z"), Some(86_400));
    assert_eq!(parse_unix("2026-12-08"), Some(1_796_688_000));
    assert_eq!(parse_unix("2026-12-08T17:00:43Z"), Some(1_796_749_243));
    assert_eq!(parse_unix("2024-02-29"), Some(1709164800));
    assert_eq!(parse_unix("2026-02-29"), None);
    assert_eq!(parse_unix("2026-13-01"), None);
    assert_eq!(parse_unix("2026-12-32"), None);
    assert_eq!(parse_unix("2026-12-08T24:00:00Z"), None);
    assert_eq!(parse_unix("not-a-date"), None);
    assert_eq!(parse_unix("20261208"), None);
}

#[test]
fn computes_coarse_relative_units() {
    let base = "2026-12-08T17:00:43Z";
    let at = parse_unix(base).unwrap();
    assert_eq!(
        relative_since(base, at + 45),
        Some(RelativeTime {
            amount: 0,
            unit: RelativeUnit::Now
        })
    );
    assert_eq!(
        relative_since(base, at + 5 * 60),
        Some(RelativeTime {
            amount: 5,
            unit: RelativeUnit::Minute
        })
    );
    assert_eq!(
        relative_since(base, at + 3 * 3_600),
        Some(RelativeTime {
            amount: 3,
            unit: RelativeUnit::Hour
        })
    );
    assert_eq!(
        relative_since(base, at + 3 * 86_400),
        Some(RelativeTime {
            amount: 3,
            unit: RelativeUnit::Day
        })
    );
    assert_eq!(
        relative_since(base, at + 45 * 86_400),
        Some(RelativeTime {
            amount: 1,
            unit: RelativeUnit::Month
        })
    );
    assert_eq!(
        relative_since(base, at + 400 * 86_400),
        Some(RelativeTime {
            amount: 1,
            unit: RelativeUnit::Year
        })
    );
    assert_eq!(
        relative_since(base, at - 300),
        Some(RelativeTime {
            amount: 0,
            unit: RelativeUnit::Now
        })
    );
}

#[test]
fn formats_iso_timestamps_that_parse_back() {
    assert_eq!(format_unix(0), "1970-01-01T00:00:00Z");
    assert_eq!(format_unix(1_796_749_243), "2026-12-08T17:00:43Z");
    assert_eq!(format_unix(-1), "1969-12-31T23:59:59Z");
    assert_eq!(parse_unix(&format_unix(1_796_749_243)), Some(1_796_749_243));
    assert!(now_iso().ends_with('Z'));
}

#[test]
fn future_and_unparseable_values_are_handled() {
    assert_eq!(relative_seconds(-10).unit, RelativeUnit::Now);
    assert_eq!(relative_seconds(0).unit, RelativeUnit::Now);
    assert_eq!(relative_seconds(59).unit, RelativeUnit::Now);
    assert_eq!(relative_seconds(60).unit, RelativeUnit::Minute);
    assert_eq!(relative_seconds(30 * 86_400).unit, RelativeUnit::Month);
    assert_eq!(relative_seconds(365 * 86_400).unit, RelativeUnit::Year);
    assert_eq!(relative_since("bad", 0), None);
    assert!(now_unix() > 0);
}
