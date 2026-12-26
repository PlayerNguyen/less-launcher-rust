//! Name, description and RAM fields for the edit-instance dialog.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{
    Icon, Palette, form_field, slider, spacing, text_area, text_field,
};
use rune::{El, Tx, col, text};

use super::super::form_error::error_text;
use super::super::meta_chip::accent_chip;
use crate::state::{EditErrorField, InstanceEditDraft, LessState};

fn name_section(
    s: &LessState,
    draft: &InstanceEditDraft,
    p: &Palette,
    lang: Lang,
) -> El {
    let label = i18n::tr(lang, Key::FieldInstanceName);
    let input = text_field(
        p,
        &draft.name,
        "edit-instance-name",
        label,
        i18n::tr(lang, Key::PlaceholderInstanceName),
        text_style::INPUT,
        |s: &mut LessState| &mut s.instance_edit.as_mut().expect("edit draft").name,
    )
    .on_input_change(|s: &mut LessState, _| {
        s.dialog_error = None;
        s.edit_error_field = None;
    })
    .on_submit(|s: &mut LessState, tx: &mut Tx| s.submit_edit_instance(tx));
    let mut section = col()
        .w_full()
        .gap(spacing::S1_5)
        .child(text(label).font(text_style::SM_MED).color(p.text))
        .child(input);
    if s.edit_error_field == Some(EditErrorField::Name)
        && let Some(error) = s.dialog_error.as_deref()
    {
        section = section.child(error_text(p, "edit-error-name", error));
    }
    section
}

fn description_field(draft: &InstanceEditDraft, p: &Palette, lang: Lang) -> El {
    let label = i18n::tr(lang, Key::FieldInstanceDescription);
    form_field(
        p,
        label,
        None,
        None,
        text_area(
            p,
            &draft.description,
            "edit-instance-description",
            label,
            i18n::tr(lang, Key::PlaceholderInstanceDescription),
            text_style::INPUT,
            2,
            4,
            |s: &mut LessState| {
                &mut s.instance_edit.as_mut().expect("edit draft").description
            },
        ),
    )
}

fn ram_section(draft: &InstanceEditDraft, p: &Palette, lang: Lang) -> El {
    let label = i18n::tr(lang, Key::FieldAllocatedRam);
    let value = format!("{} GB", draft.ram_gb);
    col()
        .w_full()
        .gap(spacing::S2)
        .child(
            rune::row()
                .w_full()
                .justify_between()
                .center_y()
                .child(text(label).font(text_style::SM_MED).color(p.text))
                .child(accent_chip(p, Icon::Cpu, value.clone())),
        )
        .child(slider(
            p,
            "edit-instance-ram",
            draft.ram_gb as f32,
            less_core::MIN_RAM_GB as f32..=less_core::MAX_RAM_GB as f32,
            1.0,
            i18n::tr(lang, Key::FieldAllocatedRam),
            value,
            |s: &mut LessState, value, _| s.set_edit_ram(value),
        ))
}

pub(super) fn basics(s: &LessState, p: &Palette, lang: Lang) -> El {
    let Some(draft) = &s.instance_edit else {
        return col();
    };
    col()
        .w_full()
        .gap(spacing::S5)
        .child(name_section(s, draft, p, lang))
        .child(description_field(draft, p, lang))
        .child(ram_section(draft, p, lang))
}
