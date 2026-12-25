//! Minecraft version selector for the edit-instance dialog.

use less_i18n::{self as i18n, Key, Lang};
use less_instance::{ARG_MINECRAFT_VERSION, VANILLA_PROVIDER_ID, WizardArgumentKind};
use less_ui::{
    Palette, SelectOption, SelectSpec, control, form_field, select_overlays, select_trigger,
    spacing,
};
use rune::{El, Tx, col};

use crate::state::LessState;

const DIALOG_INNER_WIDTH: f32 = control::DIALOG_SM - spacing::S6 * 2.0;

pub(super) fn version_field(
    s: &LessState,
    p: &Palette,
    lang: Lang,
    overlays: &mut Vec<El>,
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
    let spec = SelectSpec::new(
        "edit-instance-version",
        "edit-instance-version-trigger",
        i18n::tr(lang, Key::FieldMcVersion),
        i18n::tr(lang, Key::FieldMcVersion),
        options,
        (!current_version.is_empty()).then_some(current_version),
        draft.version_open,
    )
    .with_menu_width(DIALOG_INNER_WIDTH);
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
    form_field(
        p,
        i18n::tr(lang, Key::FieldMcVersion),
        None,
        None,
        trigger,
    )
}
