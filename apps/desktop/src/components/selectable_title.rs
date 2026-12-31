//! Title row text shared by selectable cards.

use less_ui::text_style;
use less_ui::Palette;
use rune::{El, text};

/// Builds the truncated title text for a selectable card, emphasizing it when selected.
///
/// # Arguments
///
/// * `p` - Resolved theme palette providing the title colors.
/// * `label` - Title text to render.
/// * `selected` - Whether the card is selected, which strengthens the text color.
///
/// # Returns
///
/// A truncated text element styled as a card title.
///
/// # Examples
///
/// ```rust,ignore
/// let title = selectable_title(&palette, "Vanilla".to_string(), true);
/// ```
pub(crate) fn selectable_title(p: &Palette, label: String, selected: bool) -> El {
    text(label)
        .font(text_style::SM_SEMIBOLD)
        .color(if selected { p.text_strong } else { p.text })
        .grow(1.0)
        .min_w(0.0)
        .truncate()
}
