//! Launcher-wide General settings view.

use less_i18n::{self as i18n, Key};
use less_ui::{Icon, Palette, spacing};
use rune::Tx;
use rune::{El, col};

use super::shell;
use crate::state::{GeneralSettingsSection, LessState};

pub(super) fn view(s: &LessState, p: &Palette, overlays: &mut Vec<El>) -> El {
    let lang = s.lang;
    let active = s.general_settings_section;
    let nav = col()
        .w_full()
        .gap(spacing::S0_5)
        .child(section_item(
            p,
            "general",
            i18n::tr(lang, Key::GeneralSectionGeneral),
            Icon::Sliders,
            active == GeneralSettingsSection::General,
            GeneralSettingsSection::General,
        ))
        .child(section_item(
            p,
            "instances",
            i18n::tr(lang, Key::GeneralSectionInstances),
            Icon::Layers,
            active == GeneralSettingsSection::Instances,
            GeneralSettingsSection::Instances,
        ))
        .child(section_item(
            p,
            "java",
            i18n::tr(lang, Key::GeneralSectionJava),
            Icon::Coffee,
            active == GeneralSettingsSection::Java,
            GeneralSettingsSection::Java,
        ))
        .child(section_item(
            p,
            "updates",
            i18n::tr(lang, Key::GeneralSectionUpdates),
            Icon::RefreshCw,
            active == GeneralSettingsSection::Updates,
            GeneralSettingsSection::Updates,
        ))
        .child(section_item(
            p,
            "about",
            i18n::tr(lang, Key::GeneralSectionAbout),
            Icon::Info,
            active == GeneralSettingsSection::About,
            GeneralSettingsSection::About,
        ));
    let content = match active {
        GeneralSettingsSection::General => col()
            .w_full()
            .gap(spacing::S4)
            .child(super::theme_card::theme_card(s, p, lang, overlays))
            .child(super::language_card::language_card(s, p, lang, overlays)),
        GeneralSettingsSection::Instances => {
            super::instances_section::instances_section(s, p, lang)
        }
        GeneralSettingsSection::Java => super::java_section::java_section(s, p, lang),
        GeneralSettingsSection::Updates => super::updates_section::updates_section(s, p, lang),
        GeneralSettingsSection::About => super::about_section::about_section(p, lang),
    };
    shell::settings_page(
        p,
        i18n::tr(lang, Key::GeneralSettingsTitle),
        i18n::tr(lang, Key::GeneralSettingsSubtitle),
        nav,
        content,
    )
}

fn section_item(
    p: &Palette,
    key: &'static str,
    label: &str,
    glyph: Icon,
    active: bool,
    section: GeneralSettingsSection,
) -> El {
    shell::section_item(
        p,
        key,
        label,
        glyph,
        active,
        move |s: &mut LessState, _tx: &mut Tx| s.general_settings_section = section,
    )
}
