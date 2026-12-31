//! Theme selector settings card.

use less_core::ThemeId;
use less_i18n::{self as i18n, Key, Lang};
use less_ui::{Palette, SelectOption, SelectSpec, select_overlays, select_trigger};
use rune::{El, Tx};

use super::layout::setting_card;
use crate::state::LessState;

/// Builds the theme selector settings card and registers its dropdown overlays.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the selected theme and select open state.
/// * `p` - Resolved color palette for the active theme.
/// * `lang` - Active UI language used to localize theme labels.
/// * `overlays` - Mutable overlay list to which the theme select popup elements are appended.
///
/// # Returns
///
/// A settings card element containing the theme select trigger.
///
/// # Examples
///
/// ```rust,ignore
/// let mut overlays = Vec::new();
/// let card = theme_card(&state, &p, state.lang, &mut overlays);
/// ```
pub(super) fn theme_card(s: &LessState, p: &Palette, lang: Lang, overlays: &mut Vec<El>) -> El {
    let options: Vec<SelectOption> = ThemeId::ALL
        .iter()
        .map(|theme| SelectOption::new(theme.code(), i18n::theme_label(lang, *theme)))
        .collect();
    let spec = SelectSpec::new(
        "theme-select",
        "theme-select-trigger",
        i18n::tr(lang, Key::SettingsThemeTitle),
        i18n::tr(lang, Key::SettingsThemeTitle),
        options,
        Some(s.theme.code().to_string()),
        s.theme_select_open,
    )
    .with_trigger_width(210.0)
    .with_menu_width(210.0);
    let trigger = select_trigger(p, &spec, |s: &mut LessState, _tx: &mut Tx| {
        s.theme_select_open = !s.theme_select_open
    });
    overlays.extend(select_overlays(
        p,
        &spec,
        |s: &mut LessState, _tx: &mut Tx| s.theme_select_open = false,
        |s: &mut LessState, id: &str, _tx: &mut Tx| {
            if let Some(selected) = ThemeId::from_code(id) {
                s.set_theme(selected);
            }
            s.theme_select_open = false;
        },
    ));
    setting_card(
        p,
        "settings-theme",
        i18n::tr(lang, Key::SettingsThemeTitle),
        i18n::tr(lang, Key::SettingsThemeHint),
        trigger,
    )
}
