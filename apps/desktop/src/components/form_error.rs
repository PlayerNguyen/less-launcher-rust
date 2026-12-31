//! Inline validation error row shared by dialog forms.

use less_ui::text_style;
use less_ui::{Icon, Palette, icon, spacing};
use rune::{El, row, text};

/// Renders an inline validation error row with an alert icon.
///
/// # Arguments
///
/// * `p` - Active UI palette.
/// * `key` - Stable element key for the error row.
/// * `message` - Error message text to display.
///
/// # Returns
///
/// A row element containing the alert icon and wrapped error text.
///
/// # Examples
///
/// ```rust,ignore
/// let error = error_text(&palette, "edit-error-version", "Version is required");
/// ```
pub(crate) fn error_text(p: &Palette, key: &'static str, message: &str) -> El {
    row()
        .key(key)
        .w_full()
        .center_y()
        .gap(spacing::S1_5)
        .child(icon(Icon::Alert, 13.0, p.red_soft))
        .child(
            text(message.to_string())
                .font(text_style::SM_MED)
                .color(p.red_soft)
                .wrap(),
        )
}
