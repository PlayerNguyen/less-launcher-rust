//! Name, description and RAM fields for the edit-instance dialog.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{Palette, form_field, slider, spacing, text_area, text_field};
use rune::{El, col, row, text};

use crate::state::LessState;

pub(super) fn basic_fields(s: &LessState, p: &Palette, lang: Lang) -> El {
    let Some(draft) = &s.instance_edit else {
        return col();
    };
    let name = form_field(
        p,
        i18n::tr(lang, Key::FieldInstanceName),
        None,
        None,
        text_field(
            p,
            &draft.name,
            "edit-instance-name",
            i18n::tr(lang, Key::FieldInstanceName),
            i18n::tr(lang, Key::PlaceholderInstanceName),
            text_style::INPUT,
            |s: &mut LessState| &mut s.instance_edit.as_mut().expect("edit draft").name,
        ),
    );
    let description = form_field(
        p,
        i18n::tr(lang, Key::FieldInstanceDescription),
        None,
        None,
        text_area(
            p,
            &draft.description,
            "edit-instance-description",
            i18n::tr(lang, Key::FieldInstanceDescription),
            i18n::tr(lang, Key::PlaceholderInstanceDescription),
            text_style::INPUT,
            2,
            4,
            |s: &mut LessState| {
                &mut s.instance_edit.as_mut().expect("edit draft").description
            },
        ),
    );
    let ram = col()
        .w_full()
        .gap(spacing::S1_5)
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(
                    text(i18n::tr(lang, Key::FieldAllocatedRam))
                        .font(text_style::SM_MED)
                        .color(p.text),
                )
                .child(
                    text(format!("{} GB", draft.ram_gb))
                        .font(text_style::SM_MED)
                        .color(p.accent_bright),
                ),
        )
        .child(slider(
            p,
            "edit-instance-ram",
            draft.ram_gb as f32,
            less_core::MIN_RAM_GB as f32..=less_core::MAX_RAM_GB as f32,
            1.0,
            i18n::tr(lang, Key::FieldAllocatedRam),
            format!("{} GB", draft.ram_gb),
            |s: &mut LessState, value, _| s.set_edit_ram(value),
        ));
    col()
        .w_full()
        .gap(spacing::S3)
        .child(name)
        .child(description)
        .child(ram)
}
