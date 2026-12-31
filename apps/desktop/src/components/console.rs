//! Console view: filterable, virtualized log stream.

use less_core::LogFilter;
use less_i18n::{self as i18n, Key};
use less_ui::section_header;
use less_ui::text_style;
use less_ui::{
    ButtonKind, ButtonSize, Icon, Palette, action_button, card, control, icon, radius, segment,
    segmented_bar, spacing,
};
use rune::{El, ScrollSpec, Tx, col, el, row, text};

use super::console_rows;
use crate::state::LessState;

/// Builds the console view with level filters, line count, clear action, and log stream.
///
/// # Arguments
///
/// * `s` - Current launcher state providing logs and the active log filter.
/// * `p` - Theme palette used for the log panel and controls.
///
/// # Returns
///
/// Returns a Rune element rendering the complete console view.
///
/// # Examples
///
/// ```rust,ignore
/// // Inside the main view renderer for the Console tab.
/// let el = view(&state, &palette);
/// ```
pub fn view(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let mut segmented = segmented_bar(p);
    for filter in LogFilter::ALL {
        let active = s.log_filter == filter;
        let active_color = match filter {
            LogFilter::All => p.text_strong,
            LogFilter::Info => p.accent_bright,
            LogFilter::Warn => p.amber,
            LogFilter::Error => p.red_soft,
        };
        segmented = segmented.child(segment(
            p,
            format!("log-filter-{}", filter.label()),
            i18n::tf(lang, Key::ConsoleFilterLabel, &[("level", filter.label())]),
            active,
            text(filter.label())
                .font(text_style::mono(11.0, 600.0))
                .color(if active { active_color } else { p.faint })
                .a11y_hidden(),
            move |s: &mut LessState, tx: &mut Tx| {
                s.log_filter = filter;
                s.arm_timers(tx);
            },
        ));
    }

    let indices = console_rows::visible_indices(s);
    let count = indices.len();
    let count_label = count.to_string();
    let mut output = col()
        .key("console-output")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::stick_bottom());

    if count == 0 {
        output = output.padding(spacing::S4).child(
            el().w_full().grow(1.0).center().child(
                col()
                    .center()
                    .gap(spacing::S2)
                    .child(icon(Icon::Terminal, 20.0, p.dim))
                    .child(
                        text(i18n::tr(lang, Key::ConsoleEmpty))
                            .font(text_style::SM)
                            .color(p.faint),
                    ),
            ),
        );
    } else {
        output = output.child(console_rows::log_rows(s, indices));
    }

    let log_panel = card(p)
        .key("console-card")
        .w_full()
        .h(440.0)
        .clip_rounded(radius::R2XL)
        .fill(p.bg_deep)
        .child(
            row()
                .w_full()
                .h(control::NAV_ITEM)
                .px(spacing::S4)
                .center_y()
                .justify_between()
                .border_sides([0.0, 0.0, control::BORDER, 0.0], p.line_soft)
                .child(
                    row()
                        .center_y()
                        .gap(spacing::S2)
                        .child(icon(Icon::Terminal, 13.0, p.faint))
                        .child(
                            text("client.log")
                                .font(text_style::mono(11.5, 500.0))
                                .color(p.muted),
                        ),
                )
                .child(
                    text(i18n::tf(
                        lang,
                        Key::ConsoleLines,
                        &[("count", count_label.as_str())],
                    ))
                    .key("console-lines")
                    .font(text_style::CAPTION)
                    .color(p.faint),
                ),
        )
        .child(output);

    col()
        .key("view-console")
        .w_full()
        .gap(spacing::S4)
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(spacing::S3)
                .child(section_header(
                    p,
                    i18n::tr(lang, Key::ConsoleTitle),
                    i18n::tr(lang, Key::ConsoleSubtitle),
                ))
                .child(
                    row()
                        .center_y()
                        .gap(spacing::S2)
                        .child(segmented)
                        .child(action_button(
                            p,
                            "console-clear",
                            i18n::tr(lang, Key::ConsoleClear),
                            Some(Icon::Trash),
                            ButtonKind::Ghost,
                            ButtonSize::Small,
                            |s: &mut LessState, tx: &mut Tx| {
                                s.clear_logs();
                                s.arm_timers(tx);
                            },
                        )),
                ),
        )
        .child(log_panel)
}
