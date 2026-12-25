//! Console view: filterable, scrollable log stream.

use less_core::LogFilter;
use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{ButtonKind, ButtonSize, Icon, Palette, icon};
use rune::{Color, El, ScrollSpec, Tx, col, el, row, text};

use crate::state::LessState;
use crate::widgets::{action_button, section_header};

pub fn view(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let mut segmented = row()
        .padding(3.0)
        .gap(2.0)
        .radius(10.0)
        .fill(p.field)
        .border(1.0, p.line);
    for filter in LogFilter::ALL {
        let active = s.log_filter == filter;
        let active_color = match filter {
            LogFilter::All => p.text_strong,
            LogFilter::Info => p.accent_bright,
            LogFilter::Warn => p.amber,
            LogFilter::Error => p.red_soft,
        };
        segmented = segmented.child(
            el()
                .key(format!("log-filter-{}", filter.label()))
                .role("button")
                .label(i18n::tf(lang, Key::ConsoleFilterLabel, &[("level", filter.label())]))
                .focusable(true)
                .px(10.0)
                .py(5.0)
                .radius(7.0)
                .fill(if active { p.raised } else { Color::TRANSPARENT })
                .hover(p.raised)
                .on_press(move |s: &mut LessState, tx: &mut Tx| {
                    s.log_filter = filter;
                    s.arm_timers(tx);
                })
                .child(
                    text(filter.label())
                        .font(text_style::mono(11.0, 600.0))
                        .color(if active { active_color } else { p.faint })
                        .a11y_hidden(),
                ),
        );
    }

    let logs: Vec<_> = s.visible_logs().collect();
    let mut output = col()
        .key("console-output")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .padding(16.0)
        .gap(7.0)
        .scroll(ScrollSpec::stick_bottom())
        .selection_group(true);

    if logs.is_empty() {
        output = output.child(
            el()
                .w_full()
                .grow(1.0)
                .center()
                .child(
                    col()
                        .center()
                        .gap(8.0)
                        .child(icon(Icon::Terminal, 20.0, p.dim))
                        .child(
                            text(i18n::tr(lang, Key::ConsoleEmpty))
                                .font(text_style::SMALL)
                                .color(p.faint),
                        ),
                ),
        );
    } else {
        for (i, entry) in logs.iter().enumerate() {
            output = output.child(
                row()
                    .key(format!("log-{i}"))
                    .w_full()
                    .items_start()
                    .gap(10.0)
                    .child(
                        text(format!("[{}]", entry.time))
                            .font(text_style::mono(11.0, 400.0))
                            .color(p.dim)
                            .shrink()
                            .selectable(true)
                            .selection_color(p.accent.alpha(0.35)),
                    )
                    .child(
                        el().w(44.0).shrink().child(
                            text(entry.level.label())
                                .font(text_style::mono(11.0, 600.0))
                                .color(p.log_color(entry.level))
                                .selectable(true)
                                .selection_color(p.accent.alpha(0.35)),
                        ),
                    )
                    .child(
                        text(entry.message.clone())
                            .key(format!("log-message-{i}"))
                            .grow(1.0)
                            .min_w(0.0)
                            .wrap()
                            .font(text_style::mono(11.5, 400.0).lh(18.0))
                            .color(p.text)
                            .selectable(true)
                            .selection_color(p.accent.alpha(0.35)),
                    ),
            );
        }
    }

    let log_panel = col()
        .key("console-card")
        .w_full()
        .h(440.0)
        .radius(14.0)
        .fill(p.bg_deep)
        .border(1.0, p.line_soft)
        .clip_rounded(14.0)
        .child(
            row()
                .w_full()
                .h(38.0)
                .px(16.0)
                .center_y()
                .justify_between()
                .border_sides([0.0, 0.0, 1.0, 0.0], p.line_soft)
                .child(
                    row()
                        .center_y()
                        .gap(8.0)
                        .child(icon(Icon::Terminal, 13.0, p.faint))
                        .child(text("client.log").font(text_style::mono(11.5, 500.0)).color(p.muted)),
                )
                .child(
                    text(i18n::tf(lang, Key::ConsoleLines, &[("count", &logs.len().to_string())]))
                        .font(text_style::CAPTION)
                        .color(p.faint),
                ),
        )
        .child(output);

    col()
        .key("view-console")
        .w_full()
        .gap(16.0)
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(12.0)
                .child(section_header(
                    p,
                    i18n::tr(lang, Key::ConsoleTitle),
                    i18n::tr(lang, Key::ConsoleSubtitle),
                ))
                .child(
                    row()
                        .center_y()
                        .gap(8.0)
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
