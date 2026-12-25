//! Basic surfaces and small display primitives.

use rune::{Color, El, col, el, row, text};

use crate::{Icon, Palette, control, icon, radius, spacing, text_style};

/// Base card: elevated graphite surface with `rounded-2xl` and a hairline border.
pub fn card(p: &Palette) -> El {
    col()
        .radius(radius::R2XL)
        .fill(p.card)
        .border(control::BORDER, p.line_soft)
}

/// Rounded badge/chip.
pub fn badge(p: &Palette, label: impl Into<String>, fg: Color, bg: Color, border: Color) -> El {
    let _ = p;
    let label = label.into();
    el().px(spacing::S2)
        .py(spacing::S0_5)
        .radius(radius::FULL)
        .fill(bg)
        .border(control::BORDER, border)
        .items_center()
        .child(
            text(label)
                .font(text_style::CAPTION)
                .color(fg)
                .a11y_hidden(),
        )
}

/// Small coloured status dot.
pub fn dot(color: Color, size: f32) -> El {
    el().size(size, size)
        .radius(size)
        .fill(color)
        .shrink()
        .a11y_hidden()
}
/// Thin progress track with a restrained accent fill.
pub fn progress_bar(p: &Palette, percent: u8, height: f32) -> El {
    let frac = percent.min(100) as f32 / 100.0;
    let mut track = row().w_full().h(height).fill(p.line_soft);
    if frac <= 0.0 {
        track = track.child(el().w(0.0));
    } else {
        track = track.child(el().h_full().grow(frac).fill(p.accent)).child(
            el().h_full()
                .grow((1.0 - frac).max(0.0001))
                .fill(Color::TRANSPARENT),
        );
    }
    track
}

pub fn divider(p: &Palette) -> El {
    el().w_full()
        .h(control::BORDER)
        .fill(p.line_soft)
        .a11y_hidden()
}

pub fn section_header(p: &Palette, title: &str, subtitle: &str) -> El {
    col()
        .gap(spacing::S1)
        .child(text(title).font(text_style::XL).color(p.text_strong))
        .child(text(subtitle).font(text_style::SM.lh(18.0)).color(p.muted))
}

/// Label + value pair used in hero stat strips.
pub fn stat(p: &Palette, label: &str, value: String, color: Color) -> El {
    col()
        .grow(1.0)
        .min_w(0.0)
        .gap(spacing::S1)
        .child(text(label).font(text_style::CAPTION).color(p.faint))
        .child(text(value).font(text_style::BASE_SEMIBOLD).color(color))
}

/// Rounded icon tile used by lists, cards and settings rows.
pub fn icon_tile(p: &Palette, glyph: Icon, size: f32, glyph_size: f32, hue: Color) -> El {
    el().size(size, size)
        .radius(radius::LG)
        .center()
        .fill(p.raised)
        .border(control::BORDER, p.line_soft)
        .shrink()
        .child(icon(glyph, glyph_size, hue))
}