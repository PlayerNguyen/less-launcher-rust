use less_i18n::{self as i18n, Key};
use less_ui::{Palette, form_field, text_field};
use less_ui::text_style;
use rune::{El, Tx};

use super::{kind_note, kind_selector};
use crate::components::dialog::finish_dialog;
use crate::state::LessState;

pub(super) fn body(s: &LessState, p: &Palette, shell: El) -> El {
    let lang = s.lang;
    let username_input = text_field(
        p,
        &s.draft_username,
        "draft-username",
        i18n::tr(lang, Key::FieldUsername),
        i18n::tr(lang, Key::PlaceholderUsername),
        text_style::INPUT,
        |s: &mut LessState| &mut s.draft_username,
    )
    .autofocus()
    .on_submit(|s: &mut LessState, tx: &mut Tx| s.submit_add_account(tx));
    let note = kind_note(s);
    let body = shell
        .child(form_field(
            p,
            i18n::tr(lang, Key::FieldUsername),
            None,
            None,
            username_input,
        ))
        .child(kind_selector(s, p))
        .child(
            rune::text(note)
                .w_full()
                .wrap()
                .font(text_style::SM.lh(18.0))
                .color(p.muted),
        );
    finish_dialog(
        p,
        lang,
        body,
        s.dialog_error.as_ref(),
        "dialog-add-account-submit",
        i18n::tr(lang, Key::AccountsAdd),
        |s: &mut LessState, tx: &mut Tx| s.submit_add_account(tx),
    )
}
