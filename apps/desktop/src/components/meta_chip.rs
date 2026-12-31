//! Compact icon + value chips shared by instance previews.

use less_ui::text_style;
use less_ui::{Icon, Palette, control, icon, radius, spacing};
use rune::tok::TextStyle;
use rune::{Color, El, row, text};

/// Builds a rounded chip containing an icon and styled label text.
///
/// # Arguments
///
/// * `glyph` - Icon rendered before the label.
/// * `label` - Text displayed inside the chip.
/// * `fg` - Foreground color for the icon and text.
/// * `bg` - Background fill color of the chip.
/// * `border` - Border color of the chip.
/// * `style` - Text style applied to the label.
///
/// # Returns
///
/// A row element rendering the chip.
///
/// # Examples
///
/// ```rust,ignore
/// let chip = chip(Icon::Box, "Vanilla".to_string(), fg, bg, border, text_style::CAPTION);
/// ```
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

/// Builds a muted neutral chip with an icon and caption text.
///
/// # Arguments
///
/// * `p` - Resolved theme palette used for muted styling.
/// * `glyph` - Icon rendered before the label.
/// * `label` - Text displayed inside the chip.
///
/// # Returns
///
/// A row element rendering the muted chip.
///
/// # Examples
///
/// ```rust,ignore
/// let chip = muted_chip(&palette, Icon::Box, "Vanilla".to_string());
/// ```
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

/// Builds an accented chip with an icon and semibold text.
///
/// # Arguments
///
/// * `p` - Resolved theme palette used for accent styling.
/// * `glyph` - Icon rendered before the label.
/// * `label` - Text displayed inside the chip.
///
/// # Returns
///
/// A row element rendering the accent chip.
///
/// # Examples
///
/// ```rust,ignore
/// let chip = accent_chip(&palette, Icon::Box, "Recommended".to_string());
/// ```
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
