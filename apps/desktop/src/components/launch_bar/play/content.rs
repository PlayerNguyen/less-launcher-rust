//! Icon and label content for the launch button.

use less_ui::text_style;
use less_ui::{icon, spacing};
use rune::{El, LoopSpec, row, text};

use super::style::PlayTone;

pub(super) fn play_content(tone: &PlayTone, label: &str) -> El {
    let mut glyph = icon(tone.icon, 14.0, tone.fg).key("play-icon");
    if tone.spinner {
        glyph = glyph
            .looping(LoopSpec::rotation(1.2).essential(true))
            .a11y_hidden();
    }
    row()
        .center_y()
        .gap(spacing::S2)
        .child(glyph)
        .child(
            text(label.to_string())
                .font(text_style::BUTTON_BOLD)
                .color(tone.fg)
                .a11y_hidden(),
        )
}
