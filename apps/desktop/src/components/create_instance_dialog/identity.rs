//! Instance name, randomize control and read-only location row.

use less_i18n::{self as i18n, Key, Lang};
use less_instance::ARG_INSTANCE_NAME;
use less_ui::text_style;
use less_ui::{
    Icon, IconButtonKind, Palette, control, icon_button, spacing, text_field,
};
use rune::{El, Tx, col, row, text};

use crate::state::{LessState, WizardErrorField};

/// Builds the instance name field section with randomize button and validation error.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the draft name value and field errors.
/// * `p` - Theme palette used for input and label styling.
/// * `lang` - Active language used to localize labels, placeholder, and button text.
///
/// # Returns
///
/// Returns a Rune element rendering the name input section.
///
/// # Examples
///
/// ```rust,ignore
/// let section = name_section(&state, &palette, lang);
/// ```
pub(super) fn name_section(s: &LessState, p: &Palette, lang: Lang) -> El {
    let edit = s.wizard_values.get(ARG_INSTANCE_NAME);
    let label = i18n::tr(lang, Key::WizardNameLabel);
    let field = text_field(
        p,
        edit.expect("wizard argument initialized"),
        "wizard-arg-name",
        label,
        &i18n::wizard_argument_placeholder(lang, ARG_INSTANCE_NAME),
        text_style::INPUT,
        |s: &mut LessState| {
            s.wizard_values
                .get_mut(ARG_INSTANCE_NAME)
                .expect("wizard argument initialized")
        },
    )
    .autofocus()
    .select_all_on_focus(true)
    .on_submit(|s: &mut LessState, tx: &mut Tx| s.submit_create_instance(tx));

    let mut section = col()
        .w_full()
        .gap(spacing::S1_5)
        .child(
            text(label)
                .font(text_style::SM_MED)
                .color(p.text),
        )
        .child(
            row()
                .w_full()
                .center_y()
                .gap(spacing::S2)
                .child(field)
                .child(icon_button(
                    p,
                    "wizard-name-randomize",
                    i18n::tr(lang, Key::WizardNameRandomize),
                    Icon::Sparkle,
                    IconButtonKind::Field,
                    control::FIELD,
                    |s: &mut LessState, _tx: &mut Tx| s.randomize_wizard_name(),
                )),
        );

    if s.wizard_error_field == Some(WizardErrorField::Name)
        && let Some(error) = s.dialog_error.as_deref()
    {
        section = section.child(super::error_text(p, "wizard-error-name", error));
    }
    section
}
