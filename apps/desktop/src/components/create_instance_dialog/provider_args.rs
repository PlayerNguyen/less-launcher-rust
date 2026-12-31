//! Generic fallback fields for provider-specific wizard arguments.
//!
//! Vanilla only exposes `name` and `minecraft_version`, which have dedicated controls, so this
//! module renders nothing today. Future providers can extend their wizard arguments without
//! changing the dialog shell.

use less_i18n::{self as i18n, Key, Lang};
use less_instance::{
    ARG_INSTANCE_NAME, ARG_MINECRAFT_VERSION, InstanceWizard, WizardArgumentKind,
};
use less_ui::text_style;
use less_ui::{
    Palette, SelectOption, SelectSpec, select_overlays, select_trigger, spacing, text_field,
};
use rune::{El, Tx, col};

use super::super::dialog::field_label;
use crate::state::LessState;

/// Builds generic fields for provider-specific wizard arguments.
///
/// # Arguments
///
/// * `s` - Current launcher state providing wizard values and dropdown state.
/// * `p` - Theme palette used for field and select styling.
/// * `lang` - Active language used to localize labels and placeholders.
/// * `wizard` - Instance wizard definition containing argument descriptors.
/// * `overlays` - Output list that receives open select dropdown overlays.
/// * `menu_width` - Width in logical pixels for select dropdown menus.
///
/// # Returns
///
/// Returns a vector of Rune field elements for provider-specific arguments.
///
/// # Examples
///
/// ```rust,ignore
/// let mut overlays = Vec::new();
/// let fields = provider_args(&state, &palette, lang, &wizard, &mut overlays, 240.0);
/// ```
pub(super) fn provider_args(
    s: &LessState,
    p: &Palette,
    lang: Lang,
    wizard: &InstanceWizard,
    overlays: &mut Vec<El>,
    menu_width: f32,
) -> Vec<El> {
    let mut fields = Vec::new();
    for argument in &wizard.arguments {
        if argument.id == ARG_INSTANCE_NAME || argument.id == ARG_MINECRAFT_VERSION {
            continue;
        }
        let label = i18n::wizard_argument_label(lang, argument.id);
        let arg_id = argument.id.to_string();
        let mut field = col()
            .w_full()
            .gap(spacing::S1_5)
            .child(field_label(p, &label));
        match &argument.kind {
            WizardArgumentKind::Text => {
                let placeholder = i18n::wizard_argument_placeholder(lang, argument.id);
                let edit = s
                    .wizard_values
                    .get(argument.id)
                    .expect("wizard argument initialized");
                let input = text_field(
                    p,
                    edit,
                    format!("wizard-arg-{}", argument.id),
                    label,
                    &placeholder,
                    text_style::INPUT,
                    move |s: &mut LessState| {
                        s.wizard_values
                            .get_mut(&arg_id)
                            .expect("wizard argument initialized")
                    },
                )
                .on_submit(|s: &mut LessState, tx: &mut Tx| s.submit_create_instance(tx));
                field = field.child(input);
            }
            WizardArgumentKind::Select { options } => {
                let current = s.wizard_value(argument.id).unwrap_or("").to_string();
                let open = s.wizard_select_open.as_deref() == Some(argument.id);
                let spec = SelectSpec::new(
                    format!("wizard-arg-{}", argument.id),
                    format!("wizard-arg-{}-trigger", argument.id),
                    label,
                    i18n::tr(lang, Key::FieldMcVersion),
                    options
                        .iter()
                        .map(|o| SelectOption::new(o.value.clone(), o.label.clone()))
                        .collect(),
                    (!current.is_empty()).then_some(current),
                    open,
                )
                .with_menu_width(menu_width);
                let toggle_id = argument.id.to_string();
                field = field.child(select_trigger(p, &spec, move |s: &mut LessState, tx: &mut Tx| {
                    s.wizard_select_open =
                        if s.wizard_select_open.as_deref() == Some(toggle_id.as_str()) {
                            None
                        } else {
                            Some(toggle_id.clone())
                        };
                    s.arm_timers(tx);
                }));
                if open {
                    let option_id = argument.id.to_string();
                    overlays.extend(select_overlays(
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
