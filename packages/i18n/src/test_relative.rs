use less_date::{RelativeTime, RelativeUnit};

use super::*;

fn rel(amount: u64, unit: RelativeUnit) -> RelativeTime {
    RelativeTime { amount, unit }
}

#[test]
fn formats_all_relative_units_in_vietnamese() {
    let cases = [
        (rel(0, RelativeUnit::Now), "vừa xong"),
        (rel(1, RelativeUnit::Minute), "1 phút trước"),
        (rel(5, RelativeUnit::Minute), "5 phút trước"),
        (rel(1, RelativeUnit::Hour), "1 giờ trước"),
        (rel(3, RelativeUnit::Hour), "3 giờ trước"),
        (rel(1, RelativeUnit::Day), "1 ngày trước"),
        (rel(3, RelativeUnit::Day), "3 ngày trước"),
        (rel(1, RelativeUnit::Month), "1 tháng trước"),
        (rel(2, RelativeUnit::Month), "2 tháng trước"),
        (rel(1, RelativeUnit::Year), "1 năm trước"),
        (rel(2, RelativeUnit::Year), "2 năm trước"),
    ];
    for (relative, expected) in cases {
        assert_eq!(relative_time_label(Lang::Vi, relative), expected);
    }
}

#[test]
fn localizes_legacy_never_played_values() {
    assert_eq!(last_played_label(Lang::Vi, ""), "Chưa chơi");
    assert_eq!(last_played_label(Lang::En, ""), "Never played");
    assert_eq!(last_played_label(Lang::Vi, "Never played"), "Chưa chơi");
    assert_eq!(last_played_label(Lang::En, "Chưa chơi"), "Never played");
    assert_eq!(last_played_label(Lang::Vi, "Chưa chơi"), "Chưa chơi");
}
