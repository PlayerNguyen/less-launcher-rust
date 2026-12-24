//! Desktop-only composite widgets.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{
    ButtonKind, ButtonSize, Icon, Palette, button, button_with_icon, dot, icon,
};
use rune::{Color, El, Tx, col, el, row, text};

/// Builds a rune-kit theme matching the launcher palette.
pub fn themed_kit(p: &Palette) -> rune_kit::Kit {
    let mut kit = rune_kit::Kit::neutral(true);
    kit.c.bg_accent = p.accent_hover;
    kit.c.border_focus = p.accent_bright;
    kit
}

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
    compact: bool,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let fg = if active { p.text_strong } else { p.muted };
    let icon_color = if active { p.accent_bright } else { p.faint };
    let fill = if active { p.raised } else { Color::TRANSPARENT };
    let mut item = if compact {
        el().size(40.0, 38.0).center()
    } else {
        row().w_full().h(38.0).px(10.0).gap(11.0).center_y()
    }
    .key(format!("nav-{key}"))
    .role("button")
    .label(label)
    .focusable(true)
    .radius(9.0)
    .fill(fill)
    .hover(p.card_hover)
    .press(p.raised)
    .motion(rune::tok::motion::SNAPPY)
    .on_press(on_press)
    .child(icon(glyph, if compact { 17.0 } else { 16.0 }, icon_color));

    if !compact {
        item = item.child(text(label).font(text_style::SMALL_MED).color(fg).grow(1.0).truncate().a11y_hidden());
    }
    if compact {
        if let Some(count) = badge.filter(|count| *count > 0) {
            let (badge_label, badge_w) = if count > 9 {
                ("9+".to_string(), 16.0)
            } else {
                (count.to_string(), 13.0)
            };
            item = item.child(
                el()
                    .absolute(40.0 - badge_w - 2.0, 4.0)
                    .size(badge_w, 13.0)
                    .center()
                    .radius(6.5)
                    .fill(if active { p.accent } else { p.raised_2 })
                    .child(
                        text(badge_label)
                            .font(text_style::mono(8.5, 600.0))
                            .color(if active { p.accent_ink } else { p.muted })
                            .a11y_hidden(),
                    ),
            );
        }
    } else if let Some(count) = badge {
        item = item.child(
            text(count.to_string())
                .font(text_style::mono(10.0, 500.0))
                .color(if active { p.muted } else { p.faint })
                .a11y_hidden(),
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
    let (hover_fill, press_fill) = if danger_hover {
        (p.red.alpha(0.18), p.red.alpha(0.30))
    } else {
        (p.raised, p.line)
    };
    let mut button = el()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .size(28.0, 26.0)
        .center()
        .radius(6.0)
        .fill(Color::TRANSPARENT)
        .hover(hover_fill)
        .press(press_fill)
        .on_press(on_press);
    if danger_hover {
        button = button.hover_group_pointer();
    }
    let glyph_el = icon(glyph, 14.0, p.muted);
    button.child(if danger_hover {
        glyph_el.group_color(p.red_soft)
    } else {
        glyph_el
    })
}

pub fn logo_mark(p: &Palette, size: f32) -> El {
    el()
        .size(size, size)
        .radius(size * 0.24)
        .fill(p.accent)
        .center()
        .child(icon(Icon::Box, size * 0.62, p.accent_ink))
}

pub fn caption_mono(value: impl Into<String>, color: Color) -> El {
    let value = value.into();
    text(value).font(text_style::mono(10.5, 500.0)).color(color)
}

pub fn section_header(p: &Palette, title: &str, subtitle: &str) -> El {
    col()
        .gap(3.0)
        .child(text(title).font(text_style::HEADING).color(p.text_strong))
        .child(text(subtitle).font(text_style::SMALL.lh(18.0)).color(p.muted))
}

pub fn placeholder_text(p: &Palette, message: &str) -> El {
    el()
        .key("empty-state")
        .w_full()
        .py(44.0)
        .center()
        .radius(14.0)
        .fill(p.panel)
        .border(1.0, p.line)
        .border_dash(5.0, 5.0)
        .child(
            col()
                .center()
                .gap(8.0)
                .child(icon(Icon::Sparkle, 18.0, p.faint))
                .child(text(message).font(text_style::SMALL).color(p.muted)),
        )
}

pub fn divider(p: &Palette) -> El {
    el().w_full().h(1.0).fill(p.line_soft).a11y_hidden()
}

/// Small accent dot + label used to mark the active Java profile.
pub fn active_badge(p: &Palette, label: &str) -> El {
    row()
        .center_y()
        .gap(6.0)
        .child(dot(p.accent_bright, 6.0))
        .child(text(label.to_string()).font(text_style::SMALL_MED).color(p.accent_bright))
}

pub fn status_ready(p: &Palette, lang: Lang) -> El {
    row()
        .center_y()
        .gap(6.0)
        .child(dot(p.accent_bright, 6.0))
        .child(text(i18n::tr(lang, Key::StatusReady)).font(text_style::CAPTION).color(p.muted))
}

/// Shared leading content for an instance row (icon tile + name + subtitle).
pub fn instance_summary(
    p: &Palette,
    name: &str,
    subtitle: &str,
    selected: bool,
    hue: Color,
    tile: f32,
    glyph: f32,
) -> El {
    row()
        .center_y()
        .gap(10.0)
        .grow(1.0)
        .min_w(0.0)
        .child(
            el()
                .size(tile, tile)
                .radius(8.0)
                .center()
                .fill(hue.alpha(0.12))
                .shrink()
                .child(icon(Icon::Box, glyph, hue)),
        )
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(1.0)
                .child(
                    text(name.to_string())
                        .font(text_style::SMALL_SEMIBOLD)
                        .color(if selected { p.text_strong } else { p.text })
                        .truncate(),
                )
                .child(
                    text(subtitle.to_string())
                        .font(text_style::CAPTION)
                        .color(p.faint)
                        .truncate(),
                ),
        )
}
