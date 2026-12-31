//! Active Java profile badge.

use less_ui::text_style;
use less_ui::{Palette, dot, spacing};
use rune::{El, row, text};

/// Builds the active Java profile badge with a status dot and label.
///
/// # Arguments
///
/// * `p` - Theme palette used for the accent dot and label colors.
/// * `label` - Short text describing the active profile state.
///
/// # Returns
///
/// Returns a Rune element rendering the badge row.
///
/// # Examples
///
/// ```rust,ignore
/// let badge = active_badge(&palette, "Active");
/// ```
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
