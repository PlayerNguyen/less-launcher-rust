//! Inline validation error row shared by dialog forms.

use less_ui::text_style;
use less_ui::{Icon, Palette, icon, spacing};
use rune::{El, row, text};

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
