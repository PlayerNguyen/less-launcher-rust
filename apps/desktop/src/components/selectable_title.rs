//! Title row text shared by selectable cards.

use less_ui::text_style;
use less_ui::Palette;
use rune::{El, text};

pub(crate) fn selectable_title(p: &Palette, label: String, selected: bool) -> El {
    text(label)
        .font(text_style::SM_SEMIBOLD)
        .color(if selected { p.text_strong } else { p.text })
        .grow(1.0)
        .min_w(0.0)
        .truncate()
}
