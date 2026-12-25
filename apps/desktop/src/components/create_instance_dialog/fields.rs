//! Wizard argument field rendering for the create-instance dialog.

use less_i18n::{self as i18n, Key};
use less_instance::{ARG_INSTANCE_NAME, InstanceWizard, WizardArgumentKind};
use less_ui::text_style;
use less_ui::{
    ButtonKind, ButtonSize, Icon, Palette, SelectOption, SelectSpec, action_button, control,
    select_overlays, select_trigger, spacing, text_field,
};
use rune::{El, Tx, col, row};

use super::super::dialog::{caption_label, field_label};
use crate::state::LessState;

const DIALOG_INNER_WIDTH: f32 = control::DIALOG_SM - spacing::S6 * 2.0;

pub(super) fn wizard_fields(
    s: &LessState,
    p: &Palette,
    lang: less_i18n::Lang,
    wizard: &InstanceWizard,
    wizard_overlays: &mut Vec<El>,
) -> Vec<El> {
    let mut fields = Vec::new();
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
            fields.push(field);
        }
    fields
}
