use less_date::{RelativeTime, RelativeUnit};
use less_i18n::{self as i18n, Lang};

fn format_relative(lang: Lang, relative: RelativeTime) -> String {
    i18n::relative_time_label(lang, relative)
}

#[test]
fn formats_localized_relative_phrases() {
    let rel = |amount, unit| RelativeTime { amount, unit };
    assert_eq!(
        format_relative(Lang::En, rel(0, RelativeUnit::Now)),
        "just now"
    );
    assert_eq!(
        format_relative(Lang::En, rel(1, RelativeUnit::Minute)),
        "1 minute ago"
    );
    assert_eq!(
        format_relative(Lang::En, rel(3, RelativeUnit::Hour)),
        "3 hours ago"
    );
    assert_eq!(
        format_relative(Lang::En, rel(1, RelativeUnit::Day)),
        "1 day ago"
    );
    assert_eq!(
        format_relative(Lang::En, rel(3, RelativeUnit::Day)),
        "3 days ago"
    );
    assert_eq!(
        format_relative(Lang::Vi, rel(3, RelativeUnit::Day)),
        "3 ngày trước"
    );
    assert_eq!(
        format_relative(Lang::Vi, rel(2, RelativeUnit::Month)),
        "2 tháng trước"
    );
}
