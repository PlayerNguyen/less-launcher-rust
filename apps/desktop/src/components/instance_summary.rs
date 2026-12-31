//! Leading content for an instance row (icon tile + name + subtitle).

use less_ui::text_style;
use less_ui::{Icon, Palette, icon, radius, spacing};
use rune::{Color, El, col, el, row, text};

/// Renders an instance icon tile with its name and subtitle.
///
/// # Arguments
///
/// * `p` - Active UI palette.
/// * `name` - Instance display name.
/// * `subtitle` - Supporting line such as loader and Minecraft version.
/// * `selected` - Whether the instance is currently selected.
/// * `hue` - Accent color used for the icon tile.
/// * `tile` - Width and height of the icon tile in logical pixels.
/// * `glyph` - Icon size in logical pixels.
///
/// # Returns
///
/// A row element containing the tile and truncated name/subtitle text.
///
/// # Examples
///
/// ```rust,ignore
/// let summary = instance_summary(
///     &palette,
///     &instance.name,
///     "Fabric  ·  MC 1.21",
///     true,
///     hue,
///     32.0,
///     15.0,
/// );
/// ```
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
