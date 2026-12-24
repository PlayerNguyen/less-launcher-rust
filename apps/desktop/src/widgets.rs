//! Desktop-only composite widgets.

use less_ui::text_style;
use less_ui::{
    ButtonKind, ButtonSize, Icon, Palette, badge, button, button_with_icon, icon,
};
use rune::{Color, El, Tx, col, el, row, text};

pub fn action_button<S: 'static>(
    p: &Palette,
    key: impl Into<String>,
    label: impl Into<String>,
    glyph: Option<Icon>,
    kind: ButtonKind,
    size: ButtonSize,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    match glyph {
        Some(glyph) => button_with_icon(p, key, label, glyph, kind, size, on_press),
        None => button(p, key, label, kind, size, on_press),
    }
}

pub fn nav_item<S: 'static>(
    p: &Palette,
    key: &'static str,
    label: &'static str,
    glyph: Icon,
    active: bool,
    badge: Option<usize>,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let fg = if active { p.accent_hover } else { p.text_muted };
    let fill = if active { p.accent_soft } else { Color::TRANSPARENT };
    let border = if active { p.accent.alpha(0.22) } else { Color::TRANSPARENT };
    let mut item = row()
        .key(format!("nav-{key}"))
        .role("button")
        .label(label)
        .focusable(true)
        .w_full()
        .h(40.0)
        .px(12.0)
        .gap(12.0)
        .center_y()
        .radius(8.0)
        .fill(fill)
        .border(1.0, border)
        .hover(p.surface_700.alpha(0.6))
        .press(p.surface_700)
        .motion(rune::tok::motion::SNAPPY)
        .on_press(on_press)
        .child(icon(glyph, 16.0, fg))
        .child(text(label).font(text_style::SMALL_SEMIBOLD).color(fg).grow(1.0).truncate().a11y_hidden());
    if let Some(count) = badge {
        item = item.child(
            el()
                .px(6.0)
                .py(1.0)
                .radius(5.0)
                .fill(if active { p.accent.alpha(0.2) } else { p.surface_700 })
                .child(
                    text(count.to_string())
                        .font(text_style::mono(10.0, 600.0))
                        .color(if active { p.accent_hover } else { p.text_muted })
                        .a11y_hidden(),
                ),
        );
    }
    item
}

pub fn titlebar_icon_button<S: 'static>(
    p: &Palette,
    key: &'static str,
    label: &'static str,
    glyph: Icon,
    danger_hover: bool,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    el()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .size(30.0, 26.0)
        .center()
        .radius(6.0)
        .fill(Color::TRANSPARENT)
        .hover(if danger_hover { p.rose } else { p.surface_700 })
        .press(if danger_hover { p.rose_soft } else { p.surface_600 })
        .on_press(on_press)
        .child(icon(glyph, 14.0, p.text_muted))
}

pub fn version_badge(p: &Palette) -> El {
    badge(p, "v0.4.2-alpha", p.accent_hover, p.surface_700, p.accent.alpha(0.25))
}

pub fn status_badge(p: &Palette) -> El {
    row()
        .h(22.0)
        .px(8.0)
        .gap(6.0)
        .center_y()
        .radius(6.0)
        .fill(p.surface_800)
        .border(1.0, p.border)
        .child(less_ui::dot(p.accent, 6.0))
        .child(text("API: Sẵn sàng").font(text_style::mono(10.0, 500.0)).color(p.text_muted))
}

pub fn logo_mark(p: &Palette, size: f32) -> El {
    el()
        .size(size, size)
        .radius(size * 0.22)
        .fill(p.accent)
        .center()
        .child(icon(Icon::Box, size * 0.68, p.surface_950))
}

pub fn caption_mono(value: impl Into<String>, color: Color) -> El {
    let value = value.into();
    text(value).font(text_style::mono(10.0, 500.0)).color(color)
}

pub fn section_header(p: &Palette, title: &str, subtitle: &str) -> El {
    col()
        .gap(2.0)
        .child(text(title).font(text_style::HEADING).color(p.text_strong))
        .child(text(subtitle).font(text_style::SMALL).color(p.text_muted))
}

pub fn placeholder_text(p: &Palette, message: &str) -> El {
    el()
        .w_full()
        .py(36.0)
        .center()
        .radius(12.0)
        .fill(p.surface_850)
        .border(1.0, p.border_soft)
        .child(text(message).font(text_style::SMALL).color(p.text_faint))
}

pub fn divider(p: &Palette) -> El {
    el().w_full().h(1.0).fill(p.border_soft)
}
