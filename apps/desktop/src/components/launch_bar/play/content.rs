//! Icon and label content for the launch button.

use less_ui::text_style;
use less_ui::{icon, spacing};
use rune::{El, LoopSpec, row, text};

use super::style::PlayTone;

/// Builds the icon and label row rendered inside the play button.
///
/// # Arguments
///
/// * `tone` - Visual tone supplying icon glyph, foreground color and spinner flag.
/// * `label` - Localized button label text.
///
/// # Returns
///
/// A row element containing the icon and label text styled with the tone.
///
/// # Examples
///
/// ```rust,ignore
/// let content = play_content(&tone, "Play");
/// ```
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
