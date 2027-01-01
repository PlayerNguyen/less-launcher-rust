//! Gradient ring stops for the pulsing play button.

use less_ui::Palette;
use rune::Color;

/// Builds the purple portal-gradient color stops for the pulsing play button ring.
///
/// # Arguments
///
/// * `p` - Resolved theme palette providing portal and accent colors.
///
/// # Returns
///
/// Five gradient stops as `(position, color)` pairs spanning positions 0.0 through 1.0.
///
/// # Examples
///
/// ```rust,ignore
/// let stops = portal_ring(&palette);
/// ```
pub(super) fn portal_ring(p: &Palette) -> [(f32, Color); 5] {
    [
        (0.00, p.portal_indigo.alpha(0.28)),
        (0.15, p.portal_violet.alpha(0.96)),
        (0.24, p.portal_amethyst.alpha(0.92)),
        (0.36, p.portal_indigo.alpha(0.50)),
        (1.00, p.portal_indigo.alpha(0.28)),
    ]
}

/// Builds the red gradient color stops for the running (stop) play button ring.
///
/// # Arguments
///
/// * `p` - Resolved theme palette providing red colors.
///
/// # Returns
///
/// Five gradient stops as `(position, color)` pairs spanning positions 0.0 through 1.0.
///
/// # Examples
///
/// ```rust,ignore
/// let stops = red_ring(&palette);
/// ```
pub(super) fn red_ring(p: &Palette) -> [(f32, Color); 5] {
    [
        (0.00, p.red.alpha(0.30)),
        (0.15, p.red.alpha(0.96)),
        (0.24, p.red_soft.alpha(0.92)),
        (0.36, p.red.alpha(0.50)),
        (1.00, p.red.alpha(0.30)),
    ]
}
