//! Leading content for an instance row (icon tile + name + subtitle).

use less_ui::text_style;
use less_ui::{Icon, Palette, icon, radius, spacing};
use rune::{Color, El, col, el, row, text};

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
