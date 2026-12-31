//! Launcher logo mark.

use less_ui::{Icon, Palette, icon};
use rune::{El, el};

/// Builds the rounded square launcher logo mark containing the box icon.
///
/// # Arguments
///
/// * `p` - Resolved theme palette providing the accent fill and icon ink colors.
/// * `size` - Width and height of the square mark in logical pixels.
///
/// # Returns
///
/// An element rendering the launcher logo mark.
///
/// # Examples
///
/// ```rust,ignore
/// let mark = logo_mark(&palette, 24.0);
/// ```
pub fn logo_mark(p: &Palette, size: f32) -> El {
    el().size(size, size)
        .radius(size * 0.24)
        .fill(p.accent)
        .center()
        .child(icon(Icon::Box, size * 0.62, p.accent_ink))
}
