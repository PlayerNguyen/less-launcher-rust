//! Minecraft version selector for the edit-instance dialog.

use less_i18n::{self as i18n, Key, Lang};
use less_instance::{ARG_MINECRAFT_VERSION, VANILLA_PROVIDER_ID, WizardArgumentKind};
use less_ui::text_style;
use less_ui::{
    Palette, SelectOption, SelectSpec, select_overlays, select_trigger, spacing,
};
use rune::{El, Tx, col, text};

use crate::state::LessState;

/// Renders the Minecraft version select field for the edit-instance dialog.
///
/// # Arguments
///
/// * `s` - Current launcher state including the instance-edit draft.
/// * `p` - Active UI palette.
/// * `lang` - Language used for the field label.
/// * `overlays` - Overlay elements to append the dropdown menu to when open.
/// * `menu_width` - Width of the dropdown menu in logical pixels.
///
/// # Returns
///
/// A column element containing the field label and select trigger.
///
/// # Examples
///
/// ```rust,ignore
/// let field = version_field(&state, &palette, lang, &mut overlays, 240.0);
/// ```
pub(super) fn version_field(
    s: &LessState,
    p: &Palette,
    lang: Lang,
    overlays: &mut Vec<El>,
    menu_width: f32,
) -> El {
    let Some(draft) = &s.instance_edit else {
        return col();
    };
    let current_version = draft.version.clone();
    let mut versions: Vec<String> = s
        .wizard_definition_for(&draft.provider)
        .or_else(|| s.wizard_definition_for(VANILLA_PROVIDER_ID))
        .and_then(|wizard| {
            wizard.argument(ARG_MINECRAFT_VERSION).map(|argument| {
                match &argument.kind {
                    WizardArgumentKind::Select { options } => options
                        .iter()
                        .map(|option| option.value.clone())
                        .collect(),
                    WizardArgumentKind::Text => Vec::new(),
                }
            })
        })
        .unwrap_or_default();
    if !current_version.is_empty() && !versions.iter().any(|item| item == &current_version) {
        versions.insert(0, current_version.clone());
    }
    let options: Vec<SelectOption> = versions
        .into_iter()
        .map(|version| SelectOption::new(version.clone(), version))
        .collect();
    let label = i18n::tr(lang, Key::FieldMcVersion);
    let spec = SelectSpec::new(
        "edit-instance-version",
        "edit-instance-version-trigger",
        label,
        label,
        options,
        (!current_version.is_empty()).then_some(current_version),
        draft.version_open,
    )
    .with_menu_width(menu_width);
    let trigger = select_trigger(
        p,
        &spec,
        |s: &mut LessState, tx: &mut Tx| {
            s.toggle_edit_version_select();
            s.arm_timers(tx);
        },
    );
    if draft.version_open {
        overlays.extend(select_overlays(
            p,
            &spec,
            |s: &mut LessState, tx: &mut Tx| {
                if let Some(draft) = &mut s.instance_edit {
                    draft.version_open = false;
                }
                s.arm_timers(tx);
            },
            |s: &mut LessState, value: &str, tx: &mut Tx| {
                s.set_edit_version(value);
                s.arm_timers(tx);
            },
        ));
    }
    col()
        .w_full()
        .gap(spacing::S1_5)
        .child(text(label).font(text_style::SM_MED).color(p.text))
        .child(trigger)
}
