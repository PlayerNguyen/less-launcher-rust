//! Shared field alignment wrapper for Discovery toolbar controls.

use less_ui::{Palette, control, spacing, text_style};
use rune::{El, col, row, text};

/// Wraps a control in a labeled column with a shared field slot so Discovery controls align.
/// # Arguments
/// * `p` - Palette used to theme the caption label.
/// * `label` - Optional visible caption rendered above the control.
/// * `control` - Control element placed in the shared field slot.
/// # Returns
/// A column containing the caption line and a vertically centered field-height control slot.
/// # Examples
/// ```rust,ignore
/// let _ = field_column(p, Some("Sort by"), trigger);
/// ```
pub(super) fn field_column(p: &Palette, label: Option<&str>, control: El) -> El {
    let caption = match label {
        Some(label) => text(label.to_string()),
        None => text("\u{00A0}").a11y_hidden(),
    };
    col()
        .gap(spacing::S1)
        .child(caption.font(text_style::CAPTION).color(p.faint))
        .child(row().h(control::FIELD).center_y().child(control))
}
