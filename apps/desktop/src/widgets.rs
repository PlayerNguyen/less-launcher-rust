//! Desktop-only composite widgets.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{Icon, IconButtonKind, Palette, dot, icon, icon_button, radius, spacing};
use rune::{Color, El, Tx, col, el, row, text};

pub use less_ui::{action_button, divider, placeholder_text, section_header, themed_kit};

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
        row()
            .w_full()
            .h(38.0)
            .px(spacing::S2_5)
            .gap(spacing::S3)
            .center_y()
    }
    .key(format!("nav-{key}"))
    .role("button")
    .label(label)
    .focusable(true)
    .radius(radius::LG)
    .fill(fill)
    .hover(p.card_hover)
    .press(p.raised)
    .motion(rune::tok::motion::SNAPPY)
    .on_press(on_press)
    .child(icon(glyph, if compact { 17.0 } else { 16.0 }, icon_color));

    if !compact {
        item = item.child(
            text(label)
                .font(text_style::SM_MED)
                .color(fg)
                .grow(1.0)
                .truncate()
                .a11y_hidden(),
        );
    }
    if compact {
        if let Some(count) = badge.filter(|count| *count > 0) {
            let (badge_label, badge_w) = if count > 9 {
                ("9+".to_string(), 16.0)
            } else {
                (count.to_string(), 13.0)
            };
            item = item.child(
                el().absolute(40.0 - badge_w - 2.0, 4.0)
                    .size(badge_w, 13.0)
                    .center()
                    .radius(radius::MD)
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
    icon_button(
        p,
        key,
        label,
        glyph,
        if danger_hover {
            IconButtonKind::Danger
        } else {
            IconButtonKind::Ghost
        },
        26.0,
        on_press,
    )
}

pub fn logo_mark(p: &Palette, size: f32) -> El {
    el().size(size, size)
        .radius(size * 0.24)
        .fill(p.accent)
        .center()
        .child(icon(Icon::Box, size * 0.62, p.accent_ink))
}

pub fn caption_mono(value: impl Into<String>, color: Color) -> El {
    let value = value.into();
    text(value).font(text_style::mono(10.5, 500.0)).color(color)
}

/// Small accent dot + label used to mark the active Java profile.
pub fn active_badge(p: &Palette, label: &str) -> El {
    row()
        .center_y()
        .gap(spacing::S1_5)
        .child(dot(p.accent_bright, 6.0))
        .child(
            text(label.to_string())
                .font(text_style::SM_MED)
                .color(p.accent_bright),
        )
}

pub fn status_ready(p: &Palette, lang: Lang) -> El {
    row()
        .center_y()
        .gap(spacing::S1_5)
        .child(dot(p.accent_bright, 6.0))
        .child(
            text(i18n::tr(lang, Key::StatusReady))
                .font(text_style::CAPTION)
                .color(p.muted),
        )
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
        .gap(spacing::S2_5)
        .grow(1.0)
        .min_w(0.0)
        .child(
            el().size(tile, tile)
                .radius(radius::LG)
                .center()
                .fill(hue.alpha(0.12))
                .shrink()
                .child(icon(Icon::Box, glyph, hue)),
        )
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(spacing::PX)
                .child(
                    text(name.to_string())
                        .font(text_style::SM_SEMIBOLD)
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
