//! Display resolution settings card.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::Palette;
use rune::El;

use super::resolution_card::resolution_card;
use crate::state::LessState;

/// Builds the display resolution settings card bound to the per-instance resolution fields.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the resolution values.
/// * `p` - Resolved theme palette used for styling.
/// * `lang` - Active UI language for localized labels.
///
/// # Returns
///
/// The display resolution settings card element.
///
/// # Examples
///
/// ```rust,ignore
/// let card = display_card(&state, &palette, state.lang);
/// ```
pub(super) fn display_card(s: &LessState, p: &Palette, lang: Lang) -> El {
    resolution_card(
        p,
        lang,
        "settings-resolution",
        i18n::tr(lang, Key::SettingsWindowSize),
        i18n::tr(lang, Key::SettingsWindowSizeHint),
        &s.res_width,
        &s.res_height,
        "res-width",
        "res-height",
        |s: &mut LessState| &mut s.res_width,
        |s: &mut LessState| &mut s.res_height,
    )
}
