//! Shared game window resolution settings card.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::{Palette, spacing};
use rune::{El, TextEdit, row};

use super::layout::{res_field, stacked_card};

/// Builds a resolution settings card with width and height text fields.
///
/// # Arguments
///
/// * `p` - Resolved color palette for the active theme.
/// * `lang` - Active UI language used to localize field labels.
/// * `card_key` - Stable element key for the card container.
/// * `title` - Card heading text.
/// * `hint` - Supporting description shown under the heading.
/// * `width` - Current text edit state for the width field.
/// * `height` - Current text edit state for the height field.
/// * `width_key` - Stable element key for the width input.
/// * `height_key` - Stable element key for the height input.
/// * `width_lens` - Lens function selecting the width field on the state.
/// * `height_lens` - Lens function selecting the height field on the state.
///
/// # Returns
///
/// A stacked card element containing the width and height fields side by side.
///
/// # Examples
///
/// ```rust,ignore
/// let card = resolution_card::<LessState>(
///     &p,
///     state.lang,
///     "instance-resolution",
///     "Resolution",
///     "Game window size",
///     &width,
///     &height,
///     "width",
///     "height",
///     |s| &mut s.width,
///     |s| &mut s.height,
/// );
/// ```
pub(super) fn resolution_card<S: 'static>(
    p: &Palette,
    lang: Lang,
    card_key: &'static str,
    title: &str,
    hint: &str,
    width: &TextEdit,
    height: &TextEdit,
    width_key: &'static str,
    height_key: &'static str,
    width_lens: for<'a> fn(&'a mut S) -> &'a mut TextEdit,
    height_lens: for<'a> fn(&'a mut S) -> &'a mut TextEdit,
) -> El {
    stacked_card(
        p,
        card_key,
        title,
        hint,
        row()
            .gap(spacing::S3_5)
            .child(res_field(
                p,
                width,
                width_key,
                i18n::tr(lang, Key::SettingsWidth),
                "1280",
                width_lens,
            ))
            .child(res_field(
                p,
                height,
                height_key,
                i18n::tr(lang, Key::SettingsHeight),
                "720",
                height_lens,
            )),
    )
}
