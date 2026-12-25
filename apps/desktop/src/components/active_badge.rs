//! Active Java profile badge.

use less_ui::text_style;
use less_ui::{Palette, dot, spacing};
use rune::{El, row, text};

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
