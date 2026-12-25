//! Instance creation wizard dialog.

use less_i18n::{self as i18n, Key};
use less_instance::{available_providers, find_provider};
use less_ui::text_style;
use less_ui::{ButtonKind, ButtonSize, Icon, Palette, action_button, dot, spacing};
use rune::{El, Tx, col, row, text};

mod fields;

use super::dialog::{dialog_shell, field_label, finish_dialog};
use crate::state::LessState;

pub(crate) fn create_instance_dialog(
    s: &LessState,
    p: &Palette,
    wizard_overlays: &mut Vec<El>,
) -> El {
    let lang = s.lang;
    let providers = available_providers();
    let selected_provider =
        find_provider(&s.wizard_provider).or_else(|| providers.first().copied());

    let mut provider_buttons = row().w_full().gap(spacing::S2);
    for provider in providers {
        let provider_id = provider.id().to_string();
        let selected = selected_provider.is_some_and(|selected| selected.id() == provider.id());
        provider_buttons = provider_buttons.child(
            action_button(
                p,
                format!("wizard-provider-{}", provider.id()),
                i18n::provider_label(lang, provider.id()),
                Some(Icon::Box),
                if selected {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Secondary
                },
                ButtonSize::Regular,
                move |s: &mut LessState, _tx: &mut Tx| {
                    s.select_wizard_provider(&provider_id);
                },
            )
            .grow(1.0),
        );
    }

    let mut body = dialog_shell(
        p,
        "dialog-create-instance",
        i18n::tr(lang, Key::CreateInstanceTitle),
        i18n::tr(lang, Key::CreateInstanceSubtitle),
        lang,
    )
    .child(
        col()
            .w_full()
            .gap(spacing::S1_5)
            .child(field_label(p, i18n::tr(lang, Key::FieldInstanceProvider)))
            .child(provider_buttons),
    );

    if let Some(provider) = selected_provider {
        let provider_desc = i18n::provider_description(lang, provider.id());
        body = body.child(
            text(provider_desc)
                .w_full()
                .wrap()
                .font(text_style::SM.lh(18.0))
                .color(p.muted),
        );
        let wizard = s.wizard_definition().unwrap_or_else(|| provider.wizard());
        body = body.children(fields::wizard_fields(
            s,
            p,
            lang,
            &wizard,
            wizard_overlays,
        ));
    }

    if s.wizard_manifest_job.is_some() {
        body = body.child(
            row()
                .key("wizard-manifest-status")
                .w_full()
                .center_y()
                .gap(spacing::S2)
                .child(dot(p.amber, 6.0))
                .child(
                    text(i18n::tr(lang, Key::WizardManifestLoading))
                        .font(text_style::SM)
                        .color(p.amber),
                ),
        );
    } else if s.wizard_manifest_error.is_some() {
        body = body.child(
            text(i18n::tr(lang, Key::WizardManifestOffline))
                .key("wizard-manifest-status")
                .w_full()
                .wrap()
                .font(text_style::SM.lh(18.0))
                .color(p.amber),
        );
    }

    body = body
        .child(
            text(i18n::tr(lang, Key::WizardProviderNote))
                .w_full()
                .wrap()
                .font(text_style::SM.lh(18.0))
                .color(p.faint),
        )
        .child(
            text(i18n::tr(lang, Key::CreateInstanceNote))
                .w_full()
                .wrap()
                .font(text_style::SM.lh(18.0))
                .color(p.faint),
        );

    finish_dialog(
        p,
        lang,
        body,
        s.dialog_error.as_ref(),
        "dialog-create",
        i18n::tr(lang, Key::CreateInstanceSubmit),
        |s: &mut LessState, tx: &mut Tx| s.submit_create_instance(tx),
    )
}