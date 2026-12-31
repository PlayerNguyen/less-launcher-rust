//! Language selector settings card.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::{Palette, SelectOption, SelectSpec, select_overlays, select_trigger};
use rune::{El, Tx};

use super::layout::setting_card;
use crate::state::LessState;

/// Builds the language selector settings card and registers its dropdown overlays.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the open state of the language select.
/// * `p` - Resolved color palette for the active theme.
/// * `lang` - Active UI language used to localize labels.
/// * `overlays` - Mutable overlay list to which the language select popup elements are appended.
///
/// # Returns
///
/// A settings card element containing the language select trigger.
///
/// # Examples
///
/// ```rust,ignore
/// let mut overlays = Vec::new();
/// let card = language_card(&state, &p, state.lang, &mut overlays);
/// ```
pub(super) fn language_card(
    s: &LessState,
    p: &Palette,
    lang: Lang,
    overlays: &mut Vec<El>,
) -> El {
    let options: Vec<SelectOption> = Lang::ALL
        .iter()
        .map(|option| SelectOption::new(option.code(), option.label()))
        .collect();
    let language_spec = SelectSpec::new(
        "language-select",
        "language-select-trigger",
        i18n::tr(lang, Key::SettingsLanguageTitle),
        i18n::tr(lang, Key::SettingsLanguageTitle),
        options,
        Some(lang.code().to_string()),
        s.lang_select_open,
    )
    .with_trigger_width(210.0)
    .with_menu_width(210.0);
    let language_select = select_trigger(p, &language_spec, |s: &mut LessState, _tx: &mut Tx| {
        s.lang_select_open = !s.lang_select_open
    });
    overlays.extend(select_overlays(
        p,
        &language_spec,
        |s: &mut LessState, _tx: &mut Tx| s.lang_select_open = false,
        |s: &mut LessState, id: &str, tx: &mut Tx| {
            if let Some(selected) = Lang::from_code(id) {
                s.set_lang(selected, tx);
            }
            s.lang_select_open = false;
        },
    ));
    let language_card = setting_card(
        p,
        "settings-language",
        i18n::tr(lang, Key::SettingsLanguageTitle),
        i18n::tr(lang, Key::SettingsLanguageHint),
        language_select,
    );
    language_card
}
