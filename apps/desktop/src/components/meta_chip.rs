//! Compact icon + value chips shared by instance previews.

use less_ui::text_style;
use less_ui::{Icon, Palette, control, icon, radius, spacing};
use rune::tok::TextStyle;
use rune::{Color, El, row, text};

fn chip(
    glyph: Icon,
    label: String,
    fg: Color,
    bg: Color,
    border: Color,
    style: TextStyle,
) -> El {
    row()
        .center_y()
        .gap(spacing::S1_5)
        .px(spacing::S2)
        .py(spacing::S0_5)
        .radius(radius::FULL)
        .fill(bg)
        .border(control::BORDER, border)
        .child(icon(glyph, 12.0, fg))
        .child(text(label).font(style).color(fg))
}

pub(crate) fn muted_chip(p: &Palette, glyph: Icon, label: String) -> El {
    chip(
        glyph,
        label,
        p.muted,
        p.raised,
        p.line_soft,
        text_style::CAPTION,
    )
}

pub(crate) fn accent_chip(p: &Palette, glyph: Icon, label: String) -> El {
    chip(
        glyph,
        label,
        p.accent_bright,
        p.accent.alpha(0.16),
        p.accent_line,
        text_style::SM_SEMIBOLD,
    )
}
