//! Settings view: grouped, quiet preference cards.

mod display_card;
mod java_card;
mod java_list;
mod language_card;
mod launch_cards;
mod layout;
mod ram_card;
mod theme_card;

use less_i18n::{self as i18n, Key};
use less_ui::section_header;
use less_ui::{Palette, control, spacing};
use rune::{El, col};

use crate::state::LessState;

pub fn view(s: &LessState, p: &Palette, overlays: &mut Vec<El>) -> El {
    let lang = s.lang;
    let ram_value = s.selected_instance().map(|instance| instance.ram_gb);
    let ram_card = ram_card::ram_card(p, lang, ram_value);
    let java_list = java_list::java_list(s, p, lang);
    let java_card = java_card::java_card(p, lang, java_list);
    let display_card = display_card::display_card(s, p, lang);
    let launch_cards = launch_cards::launch_cards(s, p, lang);
    let language_card = language_card::language_card(s, p, lang, overlays);
    let theme_card = theme_card::theme_card(s, p, lang, overlays);

    col()
        .key("view-settings")
        .w_full()
        .max_w(control::CONTENT_MAX)
        .gap(spacing::S6)
        .child(section_header(
            p,
            i18n::tr(lang, Key::SettingsTitle),
            i18n::tr(lang, Key::SettingsSubtitle),
        ))
        .child(layout::group(
            p,
            i18n::tr(lang, Key::SettingsGroupAppearance),
            theme_card,
        ))
        .child(layout::group(
            p,
            i18n::tr(lang, Key::SettingsGroupLanguage),
            language_card,
        ))
        .child(layout::group(
            p,
            i18n::tr(lang, Key::SettingsGroupPerformance),
            ram_card,
        ))
        .child(layout::group(
            p,
            i18n::tr(lang, Key::SettingsGroupJava),
            java_card,
        ))
        .child(layout::group(
            p,
            i18n::tr(lang, Key::SettingsGroupDisplay),
            display_card,
        ))
        .child(layout::group(
            p,
            i18n::tr(lang, Key::SettingsGroupLaunch),
            launch_cards,
        ))
}