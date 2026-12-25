//! Supported loader choices for the edit-instance dialog.

use less_i18n::{self as i18n, Key, Lang};
use less_instance::available_loaders;
use less_ui::{ButtonKind, ButtonSize, Icon, Palette, action_button, form_field, spacing};
use rune::{El, Tx, col, row};

use crate::state::LessState;

pub(super) fn loader_fields(s: &LessState, p: &Palette, lang: Lang) -> El {
    let Some(draft) = &s.instance_edit else {
        return col();
    };
    let mut loaders = row().w_full().gap(spacing::S2);
    for &loader in available_loaders() {
        let selected = draft.loader == loader;
        let key = format!(
            "edit-instance-loader-{}",
            loader.label().to_ascii_lowercase()
        );
        loaders = loaders.child(
            action_button(
                p,
                key,
                i18n::loader_label(lang, loader),
                Some(Icon::Box),
                if selected {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Secondary
                },
                ButtonSize::Regular,
                move |s: &mut LessState, tx: &mut Tx| {
                    s.set_edit_loader(loader);
                    s.arm_timers(tx);
                },
            )
            .grow(1.0),
        );
    }
    form_field(
        p,
        i18n::tr(lang, Key::FieldModLoader),
        None,
        None,
        loaders,
    )
}
