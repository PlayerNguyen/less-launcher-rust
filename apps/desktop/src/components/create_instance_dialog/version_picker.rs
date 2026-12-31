//! Minecraft version picker section with dropdown menu.

use less_i18n::{self as i18n, Key, Lang};
use less_instance::{ARG_MINECRAFT_VERSION, WizardArgumentKind, WizardOption};
use less_ui::text_style;
use less_ui::{Palette, SelectOption, SelectSpec, select_overlays, spacing};
use rune::{El, Tx, col, text};

use super::version_trigger::trigger;
use crate::state::{LessState, WizardErrorField};

/// Returns the selectable Minecraft version options from the active wizard.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the wizard definition.
///
/// # Returns
///
/// Returns a vector of wizard options, or an empty vector when no select options exist.
///
/// # Examples
///
/// ```rust,ignore
/// let options = version_options(&state);
/// ```
fn version_options(s: &LessState) -> Vec<WizardOption> {
    s.wizard_definition()
        .as_ref()
        .and_then(|wizard| wizard.argument(ARG_MINECRAFT_VERSION))
        .map(|argument| match &argument.kind {
            WizardArgumentKind::Select { options } => options.clone(),
            WizardArgumentKind::Text => Vec::new(),
        })
        .unwrap_or_default()
}

/// Builds the Minecraft version picker section with dropdown overlay and error text.
///
/// # Arguments
///
/// * `s` - Current launcher state providing wizard version value and select state.
/// * `p` - Theme palette used for section styling and overlays.
/// * `lang` - Active language used to localize labels and validation errors.
/// * `overlays` - Output list that receives the open version dropdown overlay.
/// * `menu_width` - Width in logical pixels for the dropdown menu.
///
/// # Returns
///
/// Returns a Rune element rendering the version section and trigger.
///
/// # Examples
///
/// ```rust,ignore
/// let mut overlays = Vec::new();
/// let section = version_section(&state, &palette, lang, &mut overlays, 240.0);
/// ```
pub(super) fn version_section(
    s: &LessState,
    p: &Palette,
    lang: Lang,
    overlays: &mut Vec<El>,
    menu_width: f32,
) -> El {
    let options = version_options(s);
    let latest = options.first().map(|option| option.value.as_str());
    let current = s.wizard_value(ARG_MINECRAFT_VERSION).unwrap_or("");
    let open = s.wizard_select_open.as_deref() == Some(ARG_MINECRAFT_VERSION);
    let latest_label = i18n::tr(lang, Key::WizardLatest);
    let select_options: Vec<SelectOption> = options
        .iter()
        .enumerate()
        .map(|(index, option)| {
            let item = SelectOption::new(option.value.clone(), option.label.clone());
            if index == 0 {
                item.with_tag(latest_label)
            } else {
                item
            }
        })
        .collect();
    let label = i18n::tr(lang, Key::FieldMcVersion);
    let spec = SelectSpec::new(
        "wizard-arg-minecraft_version",
        "wizard-arg-minecraft_version-trigger",
        label,
        label,
        select_options,
        (!current.is_empty()).then(|| current.to_string()),
        open,
    )
    .with_menu_width(menu_width);
    if open {
        overlays.extend(select_overlays(
            p,
            &spec,
            |s: &mut LessState, tx: &mut Tx| {
                s.wizard_select_open = None;
                s.arm_timers(tx);
            },
            |s: &mut LessState, value: &str, tx: &mut Tx| {
                s.set_wizard_value(ARG_MINECRAFT_VERSION, value);
                s.wizard_select_open = None;
                s.arm_timers(tx);
            },
        ));
    }
    let mut section = col()
        .w_full()
        .gap(spacing::S1_5)
        .child(
            text(label)
                .font(text_style::SM_MED)
                .color(p.text),
        )
        .child(trigger(s, p, lang, label, current, latest));
    if s.wizard_error_field == Some(WizardErrorField::Version)
        && let Some(error) = s.dialog_error.as_deref()
    {
        section = section.child(super::error_text(p, "wizard-error-version", error));
    }
    section
}
