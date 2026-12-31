//! Recessed read-only field row shared by dialogs.

use less_ui::{Palette, control, radius, spacing};
use rune::{El, row};

/// Builds a recessed read-only field row container.
///
/// # Arguments
///
/// * `key` - Element key for the row.
/// * `p` - Resolved theme palette used for styling.
///
/// # Returns
///
/// An empty styled row element to which read-only value children can be appended.
///
/// # Examples
///
/// ```rust,ignore
/// let row = read_only_row("profile-path", &palette).child(text(path));
/// ```
pub(crate) fn read_only_row(key: impl Into<String>, p: &Palette) -> El {
    row()
        .key(key.into())
        .w_full()
        .h(control::FIELD)
        .px(spacing::S3)
        .center_y()
        .gap(spacing::S2)
        .radius(radius::LG)
        .fill(p.field)
        .border(control::BORDER, p.line_soft)
}
