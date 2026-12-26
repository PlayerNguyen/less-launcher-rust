//! Display resolution settings card.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::Palette;
use rune::El;

use super::resolution_card::resolution_card;
use crate::state::LessState;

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
