//! Edit-instance dialog: metadata, loader, RAM and launch overrides.

mod basic_fields;
mod override_fields;
mod version_loader;

use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{ButtonKind, Icon, Palette, modal_backdrop};
use rune::{El, Tx, el, text};

use super::dialog::{dialog_footer_with, dialog_shell};
use crate::state::LessState;

pub(crate) fn edit_instance_dialog(
    s: &LessState,
    p: &Palette,
    overlays: &mut Vec<El>,
) -> El {
    let lang = s.lang;
    let Some(draft) = &s.instance_edit else {
        return el();
    };
    let subtitle = i18n::tf(
        lang,
        Key::EditInstanceSubtitle,
        &[("name", &draft.name.text)],
    );
    let body = dialog_shell(
        p,
        "dialog-edit-instance",
        i18n::tr(lang, Key::EditInstanceTitle),
        &subtitle,
        lang,
    )
    .child(basic_fields::basic_fields(s, p, lang))
    .child(version_loader::version_loader_fields(s, p, lang, overlays))
    .child(override_fields::override_fields(s, p, lang));
    let body = if let Some(error) = s.dialog_error.as_ref() {
        body.child(
            text(error.clone())
                .w_full()
                .wrap()
                .font(text_style::SM_MED)
                .color(p.red_soft),
        )
    } else {
        body
    };
    let body = body.child(dialog_footer_with(
        p,
        lang,
        "dialog-edit-submit",
        i18n::tr(lang, Key::EditInstanceSubmit),
        Icon::Check,
        ButtonKind::Primary,
        |s: &mut LessState, tx: &mut Tx| s.submit_edit_instance(tx),
    ));
    modal_backdrop(body)
}
