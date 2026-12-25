//! Ready status indicator in the title bar.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{Palette, dot, spacing};
use rune::{El, row, text};

pub fn status_ready(p: &Palette, lang: Lang) -> El {
    row()
        .center_y()
        .gap(spacing::S1_5)
        .child(dot(p.accent_bright, 6.0))
        .child(
            text(i18n::tr(lang, Key::StatusReady))
                .font(text_style::CAPTION)
                .color(p.muted),
        )
}
