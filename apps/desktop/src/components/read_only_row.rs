//! Recessed read-only field row shared by dialogs.

use less_ui::{Palette, control, radius, spacing};
use rune::{El, row};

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
