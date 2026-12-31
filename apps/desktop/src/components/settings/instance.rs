//! Per-instance settings view (the previous Settings content).

use less_i18n::{self as i18n, Key};
use less_ui::{Icon, Palette, spacing};
use rune::col;
use rune::{El, Tx};

use super::shell;
use crate::state::{InstanceSettingsSection, LessState};

/// Builds the per-instance settings page with section navigation and active section content.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the active section and selected instance.
/// * `p` - Resolved theme palette used for styling.
///
/// # Returns
///
/// The assembled per-instance settings page element.
///
/// # Examples
///
/// ```rust,ignore
/// let page = view(&state, &palette);
/// ```
pub(super) fn view(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let active = s.instance_settings_section;
    let nav = col()
        .w_full()
        .gap(spacing::S0_5)
        .child(section_item(
            p,
            "performance",
            i18n::tr(lang, Key::SettingsGroupPerformance),
            Icon::Zap,
            active == InstanceSettingsSection::Performance,
            InstanceSettingsSection::Performance,
        ))
        .child(section_item(
            p,
            "java",
            i18n::tr(lang, Key::SettingsGroupJava),
            Icon::Coffee,
            active == InstanceSettingsSection::Java,
            InstanceSettingsSection::Java,
        ))
        .child(section_item(
            p,
            "display",
            i18n::tr(lang, Key::SettingsGroupDisplay),
            Icon::Monitor,
            active == InstanceSettingsSection::Display,
            InstanceSettingsSection::Display,
        ))
        .child(section_item(
            p,
            "launch",
            i18n::tr(lang, Key::SettingsGroupLaunch),
            Icon::Play,
            active == InstanceSettingsSection::Launch,
            InstanceSettingsSection::Launch,
        ));
    let content = match active {
        InstanceSettingsSection::Performance => super::ram_card::ram_card(
            p,
            lang,
            s.selected_instance().map(|instance| instance.ram_gb),
        ),
        InstanceSettingsSection::Java => {
            let list = super::java_list::java_list(s, p, lang);
            super::java_card::java_card(p, lang, list)
        }
        InstanceSettingsSection::Display => super::display_card::display_card(s, p, lang),
        InstanceSettingsSection::Launch => super::launch_cards::launch_cards(s, p, lang),
    };
    shell::settings_page(
        p,
        i18n::tr(lang, Key::InstanceSettingsTitle),
        i18n::tr(lang, Key::InstanceSettingsSubtitle),
        nav,
        content,
    )
}

/// Builds an instance settings navigation item that selects the given section on press.
///
/// # Arguments
///
/// * `p` - Resolved theme palette used for styling.
/// * `key` - Stable key suffix for the navigation item.
/// * `label` - Localized item label.
/// * `glyph` - Icon glyph shown for the section.
/// * `active` - Whether the section is currently active.
/// * `section` - Settings section selected when the item is pressed.
///
/// # Returns
///
/// A sidebar-style navigation item element.
///
/// # Examples
///
/// ```rust,ignore
/// let item = section_item(&palette, "performance", "Performance", Icon::Zap, true, InstanceSettingsSection::Performance);
/// ```
fn section_item(
    p: &Palette,
    key: &'static str,
    label: &str,
    glyph: Icon,
    active: bool,
    section: InstanceSettingsSection,
) -> El {
    shell::section_item(
        p,
        key,
        label,
        glyph,
        active,
        move |s: &mut LessState, _tx: &mut Tx| s.instance_settings_section = section,
    )
}
