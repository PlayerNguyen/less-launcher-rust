//! Scrollable body and responsive pane composition for the create-instance wizard.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::{Palette, spacing};
use rune::El;

use super::super::dialog_layout::DialogLayout;
use super::super::dialog_shell::{PaneKeys, two_pane_body};
use super::{identity, preview_card, provider_args, provider_rail, version_picker};
use crate::state::{LessState, WizardErrorField};

pub(super) fn main_fields(
    s: &LessState,
    p: &Palette,
    lang: Lang,
    layout: &DialogLayout,
    overlays: &mut Vec<El>,
) -> Vec<El> {
    let Some(wizard) = s.wizard_definition() else {
        return vec![super::error_text(
            p,
            "wizard-error-general",
            i18n::tr(lang, Key::ErrInstanceProviderUnsupported),
        )];
    };
    let mut fields = vec![
        preview_card::preview_card(s, p, lang),
        identity::name_section(s, p, lang),
    ];
    if let Some(location) = identity::location_row(s, p, lang) {
        fields.push(location);
    }
    fields.push(version_picker::version_section(
        s,
        p,
        lang,
        overlays,
        layout.main_inner_width,
    ));
    fields.extend(provider_args::provider_args(
        s,
        p,
        lang,
        &wizard,
        overlays,
        layout.main_inner_width,
    ));
    if s.wizard_error_field == Some(WizardErrorField::General)
        && let Some(error) = s.dialog_error.as_deref()
    {
        fields.push(super::error_text(p, "wizard-error-general", error));
    }
    fields
}

pub(super) fn body(
    s: &LessState,
    p: &Palette,
    lang: Lang,
    layout: &DialogLayout,
    overlays: &mut Vec<El>,
) -> El {
    let fields = main_fields(s, p, lang, layout, overlays);
    let keys = PaneKeys::new("wizard", "provider-rail", "rail-scroll");
    two_pane_body(
        p,
        layout,
        keys,
        provider_rail::provider_strip(s, p, lang, layout.main_inner_width),
        provider_rail::provider_rail(s, p, lang),
        spacing::S4,
        fields,
    )
}
