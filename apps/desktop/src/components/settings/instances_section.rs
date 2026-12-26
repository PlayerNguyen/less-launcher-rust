//! Instances section in General settings.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::{Palette, spacing};
use rune::{El, col};

use super::ram_card::ram_slider_card;
use super::resolution_card::resolution_card;
use crate::state::LessState;

pub(super) fn instances_section(s: &LessState, p: &Palette, lang: Lang) -> El {
    let ram_card = ram_slider_card(
        p,
        lang,
        "settings-instances-default-ram",
        "general-default-ram-slider",
        i18n::tr(lang, Key::GeneralInstancesDefaultRamTitle),
        i18n::tr(lang, Key::GeneralInstancesDefaultRamHint),
        s.default_ram_gb(),
        |s: &mut LessState, value| s.set_default_ram(value),
    );
    let resolution = resolution_card(
        p,
        lang,
        "settings-instances-default-resolution",
        i18n::tr(lang, Key::GeneralInstancesWindowSizeTitle),
        i18n::tr(lang, Key::GeneralInstancesWindowSizeHint),
        &s.default_width,
        &s.default_height,
        "settings-instances-width",
        "settings-instances-height",
        |s: &mut LessState| &mut s.default_width,
        |s: &mut LessState| &mut s.default_height,
    );
    col()
        .w_full()
        .gap(spacing::S2)
        .child(ram_card)
        .child(resolution)
}
