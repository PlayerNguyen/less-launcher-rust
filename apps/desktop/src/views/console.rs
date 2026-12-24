//! Console view: filterable, scrollable log stream.

use less_core::LogFilter;
use less_ui::text_style;
use less_ui::{ButtonKind, ButtonSize, Icon, Palette};
use rune::{El, ScrollSpec, Tx, col, row, text, el};

use crate::state::LessState;
use crate::widgets::{action_button, section_header};

pub fn view(s: &LessState, p: &Palette) -> El {
    let mut segmented = row()
        .padding(2.0)
        .gap(2.0)
        .radius(8.0)
        .fill(p.surface_800)
        .border(1.0, p.surface_700);
    for filter in LogFilter::ALL {
        let active = s.log_filter == filter;
        let color = match filter {
            LogFilter::All => p.text,
            LogFilter::Info => p.accent_hover,
            LogFilter::Warn => p.amber,
            LogFilter::Error => p.rose_soft,
        };
        segmented = segmented.child(
            el()
                .key(format!("log-filter-{}", filter.label()))
                .role("button")
                .label(format!("Lọc {}", filter.label()))
                .focusable(true)
                .px(10.0)
                .py(4.0)
                .radius(6.0)
                .fill(if active { p.surface_700 } else { rune::Color::TRANSPARENT })
                .hover(p.surface_700.alpha(0.6))
                .on_press(move |s: &mut LessState, tx: &mut Tx| {
                    s.log_filter = filter;
                    s.arm_timers(tx);
                })
                .child(
                    text(filter.label())
                        .font(text_style::mono(11.0, 600.0))
                        .color(if active { color } else { p.text_muted })
                        .a11y_hidden(),
                ),
        );
    }

    let mut output = col()
        .key("console-output")
        .w_full()
        .h(400.0)
        .padding(16.0)
        .gap(6.0)
        .radius(12.0)
        .fill(p.surface_950)
        .border(1.0, p.border_soft)
        .scroll(ScrollSpec::stick_bottom());

    let logs: Vec<_> = s.visible_logs().collect();
    if logs.is_empty() {
        output = output.child(
            text("Không có dòng nhật ký nào khớp bộ lọc.")
                .font(text_style::mono(12.0, 400.0))
                .color(p.text_dim),
        );
    } else {
        for (i, entry) in logs.into_iter().enumerate() {
            output = output.child(
                row()
                    .key(format!("log-{i}"))
                    .w_full()
                    .items_start()
                    .gap(8.0)
                    .child(
                        text(format!("[{}]", entry.time))
                            .font(text_style::mono(11.0, 400.0))
                            .color(p.text_dim)
                            .shrink(),
                    )
                    .child(
                        text(format!("[{}]", entry.level.label()))
                            .font(text_style::mono(11.0, 700.0))
                            .color(p.log_color(entry.level))
                            .shrink(),
                    )
                    .child(
                        text(entry.message.clone())
                            .grow(1.0)
                            .min_w(0.0)
                            .wrap()
                            .font(text_style::mono(11.0, 400.0))
                            .color(p.text),
                    ),
            );
        }
    }

    col()
        .key("view-console")
        .w_full()
        .gap(14.0)
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(12.0)
                .child(section_header(
                    p,
                    "Nhật ký (Console)",
                    "Đầu ra terminal thời gian thực từ JVM và Minecraft client.",
                ))
                .child(
                    row()
                        .center_y()
                        .gap(8.0)
                        .child(segmented)
                        .child(action_button(
                            p,
                            "console-clear",
                            "Xóa",
                            Some(Icon::Trash),
                            ButtonKind::Secondary,
                            ButtonSize::Small,
                            |s: &mut LessState, tx: &mut Tx| {
                                s.clear_logs();
                                s.arm_timers(tx);
                            },
                        )),
                ),
        )
        .child(output)
}
