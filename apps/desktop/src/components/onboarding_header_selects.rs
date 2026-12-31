//! Language and theme selectboxes shown in the onboarding title bar.

use less_core::ThemeId;
use less_i18n::{self as i18n, Key, Lang};
use less_ui::{Palette, SelectOption, SelectSpec, select_overlays, select_trigger};
use rune::{El, Tx};

use crate::state::LessState;

const TRIGGER_WIDTH: f32 = 118.0;
const MENU_WIDTH: f32 = 158.0;

pub(crate) fn header_selects(s: &LessState, p: &Palette) -> Vec<El> {
    let lang_spec = language_spec(s);
    let theme_spec = theme_spec(s);
    vec![
        select_trigger(p, &lang_spec, |s: &mut LessState, _tx: &mut Tx| {
            s.theme_select_open = false;
            s.lang_select_open = !s.lang_select_open;
        }),
        select_trigger(p, &theme_spec, |s: &mut LessState, _tx: &mut Tx| {
            s.lang_select_open = false;
            s.theme_select_open = !s.theme_select_open;
        }),
    ]
}

pub(crate) fn header_select_overlays(s: &LessState, p: &Palette) -> Vec<El> {
    let mut overlays = Vec::new();
    let lang_spec = language_spec(s);
    let theme_spec = theme_spec(s);
    overlays.extend(select_overlays(
        p,
        &lang_spec,
        |s: &mut LessState, _tx: &mut Tx| s.lang_select_open = false,
        |s: &mut LessState, id: &str, tx: &mut Tx| {
            if let Some(selected) = Lang::from_code(id) {
                s.set_lang(selected, tx);
            }
            s.lang_select_open = false;
        },
    ));
    overlays.extend(select_overlays(
        p,
        &theme_spec,
        |s: &mut LessState, _tx: &mut Tx| s.theme_select_open = false,
        |s: &mut LessState, id: &str, _tx: &mut Tx| {
            if let Some(selected) = ThemeId::from_code(id) {
                s.set_theme(selected);
            }
            s.theme_select_open = false;
        },
    ));
    overlays
}

fn language_spec(s: &LessState) -> SelectSpec {
    let lang = s.lang;
    let options: Vec<SelectOption> = Lang::ALL
        .iter()
        .map(|option| SelectOption::new(option.code(), option.label()))
        .collect();
    SelectSpec::new(
        "onboarding-language-select",
        "onboarding-language-select-trigger",
        i18n::tr(lang, Key::SettingsLanguageTitle),
        i18n::tr(lang, Key::SettingsLanguageTitle),
        options,
        Some(lang.code().to_string()),
        s.lang_select_open,
    )
    .with_trigger_width(TRIGGER_WIDTH)
    .with_menu_width(MENU_WIDTH)
}

fn theme_spec(s: &LessState) -> SelectSpec {
    let lang = s.lang;
    let options: Vec<SelectOption> = ThemeId::ALL
        .iter()
        .map(|theme| SelectOption::new(theme.code(), i18n::theme_label(lang, *theme)))
        .collect();
    SelectSpec::new(
        "onboarding-theme-select",
        "onboarding-theme-select-trigger",
        i18n::tr(lang, Key::SettingsThemeTitle),
        i18n::tr(lang, Key::SettingsThemeTitle),
        options,
        Some(s.theme.code().to_string()),
        s.theme_select_open,
    )
    .with_trigger_width(TRIGGER_WIDTH)
    .with_menu_width(MENU_WIDTH)
}
