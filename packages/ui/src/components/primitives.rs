//! Basic surfaces and small display primitives.

use rune::{Color, El, col, el, text};

use crate::{Icon, Palette, control, icon, radius, spacing, text_style};

/// Base card: elevated graphite surface with `rounded-2xl` and a hairline border.
///
/// # Arguments
///
/// * `p` - Theme palette supplying card fill and border colors.
///
/// # Returns
///
/// An empty rounded card column ready for children.
///
/// # Examples
///
/// ```rust,ignore
/// let el = card(&palette).child(text("Content"));
/// ```
pub fn card(p: &Palette) -> El {
    col()
        .radius(radius::R2XL)
        .fill(p.card)
        .border(control::BORDER, p.line_soft)
}

/// Rounded badge/chip.
///
/// # Arguments
///
/// * `p` - Theme palette kept for API consistency.
/// * `label` - Badge text content.
/// * `fg` - Foreground text color.
/// * `bg` - Background fill color.
/// * `border` - Hairline border color.
///
/// # Returns
///
/// A pill-shaped badge element containing the label.
///
/// # Examples
///
/// ```rust,ignore
/// let el = badge(&palette, "Latest", palette.accent_bright, palette.accent_soft, palette.accent_line);
/// ```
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
///
/// # Arguments
///
/// * `color` - Fill color of the dot.
/// * `size` - Square edge length in logical pixels.
///
/// # Returns
///
/// A shrunk circular element hidden from accessibility.
///
/// # Examples
///
/// ```rust,ignore
/// let el = dot(palette.accent, 6.0);
/// ```
pub fn dot(color: Color, size: f32) -> El {
    el().size(size, size)
        .radius(size)
        .fill(color)
        .shrink()
        .a11y_hidden()
}

/// Renders a full-width hairline divider using the palette's soft line color.
///
/// # Arguments
///
/// * `p` - Theme palette providing the divider line color.
///
/// # Returns
///
/// An accessibility-hidden divider element.
///
/// # Examples
///
/// ```rust,ignore
/// let el = divider(&palette);
/// ```
pub fn divider(p: &Palette) -> El {
    el().w_full()
        .h(control::BORDER)
        .fill(p.line_soft)
        .a11y_hidden()
}

/// Renders a section heading with title and muted subtitle.
///
/// # Arguments
///
/// * `p` - Theme palette supplying title and subtitle colors.
/// * `title` - Main section heading text.
/// * `subtitle` - Supporting description shown under the heading.
///
/// # Returns
///
/// A vertical column containing the title and subtitle text elements.
///
/// # Examples
///
/// ```rust,ignore
/// let el = section_header(&palette, "General", "Launcher appearance and behavior");
/// ```
pub fn section_header(p: &Palette, title: &str, subtitle: &str) -> El {
    col()
        .gap(spacing::S1)
        .child(text(title).font(text_style::XL).color(p.text_strong))
        .child(text(subtitle).font(text_style::SM.lh(18.0)).color(p.muted))
}

/// Label + value pair used in hero stat strips.
///
/// # Arguments
///
/// * `p` - Theme palette supplying the muted label color.
/// * `label` - Small caption above the value.
/// * `value` - Owned value text rendered prominently.
/// * `color` - Foreground color for the value.
///
/// # Returns
///
/// A flexible column containing the label and value.
///
/// # Examples
///
/// ```rust,ignore
/// let el = stat(&palette, "RAM", "4 GB".into(), palette.accent_bright);
/// ```
pub fn stat(p: &Palette, label: &str, value: String, color: Color) -> El {
    col()
        .grow(1.0)
        .min_w(0.0)
        .gap(spacing::S1)
        .child(text(label).font(text_style::CAPTION).color(p.faint))
        .child(text(value).font(text_style::BASE_SEMIBOLD).color(color))
}

/// Rounded icon tile used by lists, cards and settings rows.
///
/// # Arguments
///
/// * `p` - Theme palette supplying tile surface and border colors.
/// * `glyph` - Icon rendered centered in the tile.
/// * `size` - Square tile edge length in logical pixels.
/// * `glyph_size` - Icon edge length in logical pixels.
/// * `hue` - Icon tint color.
///
/// # Returns
///
/// A shrunk rounded tile element containing the icon.
///
/// # Examples
///
/// ```rust,ignore
/// let el = icon_tile(&palette, Icon::Settings, 32.0, 16.0, palette.accent_bright);
/// ```
pub fn icon_tile(p: &Palette, glyph: Icon, size: f32, glyph_size: f32, hue: Color) -> El {
    el().size(size, size)
        .radius(radius::LG)
        .center()
        .fill(p.raised)
        .border(control::BORDER, p.line_soft)
        .shrink()
        .child(icon(glyph, glyph_size, hue))
}