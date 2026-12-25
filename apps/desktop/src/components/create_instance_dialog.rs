//! Instance creation wizard dialog.

use less_i18n::{self as i18n, Key};
use less_instance::{ARG_INSTANCE_NAME, WizardArgumentKind, available_providers, find_provider};
use less_ui::text_style;
use less_ui::{
    ButtonKind, ButtonSize, Icon, Palette, SelectOption, SelectSpec, action_button, control, dot,
    select_overlays, select_trigger, spacing, text_field,
};
use rune::{El, Tx, col, row, text};

use super::dialog::{caption_label, dialog_shell, field_label, finish_dialog};
use crate::state::LessState;

const DIALOG_WIDTH: f32 = control::DIALOG_SM;
const DIALOG_PADDING: f32 = spacing::S6;
const DIALOG_INNER_WIDTH: f32 = DIALOG_WIDTH - DIALOG_PADDING * 2.0;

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
        for argument in &wizard.arguments {
            let arg_label = i18n::wizard_argument_label(lang, argument.id);
            let mut label_row = row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(spacing::S2)
                .child(field_label(p, &arg_label));
            if argument.id == ARG_INSTANCE_NAME {
                label_row = label_row.child(action_button(
                    p,
                    "wizard-name-randomize",
                    i18n::tr(lang, Key::WizardNameRandomize),
                    Some(Icon::Sparkle),
                    ButtonKind::Ghost,
                    ButtonSize::Small,
                    |s: &mut LessState, _tx: &mut Tx| s.randomize_wizard_name(),
                ));
            }
            let mut field = col().w_full().gap(spacing::S1_5).child(label_row);
            if let Some(help) = i18n::wizard_argument_help(lang, argument.id) {
                field = field.child(caption_label(p, help));
            }
            match &argument.kind {
                WizardArgumentKind::Text => {
                    let placeholder = i18n::wizard_argument_placeholder(lang, argument.id);
                    let arg_id = argument.id.to_string();
                    let edit = s
                        .wizard_values
                        .get(argument.id)
                        .cloned()
                        .unwrap_or_default();
                    let input = text_field(
                        p,
                        &edit,
                        format!("wizard-arg-{}", argument.id),
                        arg_label,
                        &placeholder,
                        text_style::INPUT,
                        move |s: &mut LessState| {
                            s.wizard_values
                                .get_mut(&arg_id)
                                .expect("wizard argument initialized")
                        },
                    )
                    .autofocus()
                    .select_all_on_focus(true)
                    .on_submit(|s: &mut LessState, tx: &mut Tx| s.submit_create_instance(tx));
                    field = field.child(input);
                }
                WizardArgumentKind::Select { options } => {
                    let current = s
                        .wizard_values
                        .get(argument.id)
                        .map(|edit| edit.text.trim().to_string())
                        .unwrap_or_default();
                    let select_options: Vec<SelectOption> = options
                        .iter()
                        .map(|option| SelectOption::new(option.value.clone(), option.label.clone()))
                        .collect();
                    let open = s.wizard_select_open.as_deref() == Some(argument.id);
                    let prefix = format!("wizard-arg-{}", argument.id);
                    let trigger_key = format!("{prefix}-trigger");
                    let spec = SelectSpec::new(
                        prefix,
                        trigger_key,
                        arg_label,
                        i18n::tr(lang, Key::FieldMcVersion),
                        select_options,
                        (!current.is_empty()).then_some(current),
                        open,
                    )
                    .with_menu_width(DIALOG_INNER_WIDTH);
                    let toggle_id = argument.id.to_string();
                    let trigger =
                        select_trigger(p, &spec, move |s: &mut LessState, tx: &mut Tx| {
                            s.wizard_select_open =
                                if s.wizard_select_open.as_deref() == Some(toggle_id.as_str()) {
                                    None
                                } else {
                                    Some(toggle_id.clone())
                                };
                            s.arm_timers(tx);
                        });
                    field = field.child(trigger);

                    if open {
                        let option_id = argument.id.to_string();
                        wizard_overlays.extend(select_overlays(
                            p,
                            &spec,
                            |s: &mut LessState, tx: &mut Tx| {
                                s.wizard_select_open = None;
                                s.arm_timers(tx);
                            },
                            move |s: &mut LessState, value: &str, tx: &mut Tx| {
                                s.set_wizard_value(&option_id, value);
                                s.wizard_select_open = None;
                                s.arm_timers(tx);
                            },
                        ));
                    }
                }
            }
            body = body.child(field);
        }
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
