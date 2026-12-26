//! Shared settings shell: title, sub-sidebar section nav and right content pane.

use less_ui::text_style;
use less_ui::{Icon, Palette, icon, motion, radius, section_header, spacing};
use rune::{Color, El, Tx, col, row, text};

pub(super) fn section_item<S: 'static>(
    p: &Palette,
    key: &'static str,
    label: &str,
    glyph: Icon,
    active: bool,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let (fg, icon_color, fill) = if active {
        (p.text_strong, p.accent_bright, p.raised)
    } else {
        (p.muted, p.faint, Color::TRANSPARENT)
    };
    row()
        .key(format!("settings-section-{key}"))
        .role("button")
        .label(label.to_string())
        .focusable(true)
        .w_full()
        .h(36.0)
        .px(spacing::S2_5)
        .gap(spacing::S2_5)
        .center_y()
        .radius(radius::LG)
        .fill(fill)
        .hover(p.card_hover)
        .press(p.raised_2)
        .motion(motion::SNAPPY)
        .on_press(on_press)
        .child(icon(glyph, 16.0, icon_color))
        .child(
            text(label.to_string())
                .font(text_style::SM_MED)
                .color(fg)
                .grow(1.0)
                .truncate()
                .a11y_hidden(),
        )
}

pub(super) fn settings_page(p: &Palette, title: &str, subtitle: &str, nav: El, content: El) -> El {
    col()
        .key("view-settings")
        .w_full()
        .gap(spacing::S5)
        .child(section_header(p, title, subtitle))
        .child(
            row()
                .w_full()
                .items_start()
                .gap(spacing::S6)
                .child(
                    col()
                        .key("settings-sub-sidebar")
                        .w(210.0)
                        .shrink()
                        .gap(spacing::S0_5)
                        .child(nav),
                )
                .child(
                    col()
                        .key("settings-section-content")
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(spacing::S4)
                        .child(content),
                ),
        )
}
