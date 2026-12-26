//! Header and footer chrome for the edit-instance dialog.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::{
    ButtonKind, Icon, Palette, control, modal_header, spacing,
};
use rune::{El, Tx};

use super::super::dialog::dialog_footer_with;
use super::super::dialog_layout::DialogLayout;
use crate::state::LessState;

pub(super) fn header(p: &Palette, lang: Lang, layout: &DialogLayout) -> El {
    modal_header(
        p,
        i18n::tr(lang, Key::EditInstanceTitle),
        "",
        "dialog-close",
        i18n::tr(lang, Key::DialogClose),
        |s: &mut LessState, _tx: &mut Tx| s.close_dialog(),
    )
    .shrink()
    .px(layout.outer_pad)
    .pt(spacing::S5)
    .pb(spacing::S4)
    .border_sides(
        [spacing::S0, spacing::S0, control::BORDER, spacing::S0],
        p.line_soft,
    )
}

pub(super) fn footer(p: &Palette, lang: Lang, layout: &DialogLayout) -> El {
    dialog_footer_with(
        p,
        lang,
        "dialog-edit-submit",
        i18n::tr(lang, Key::EditInstanceSubmit),
        Icon::Check,
        ButtonKind::Primary,
        |s: &mut LessState, tx: &mut Tx| s.submit_edit_instance(tx),
    )
    .shrink()
    .px(layout.outer_pad)
    .py(spacing::S4)
    .border_sides(
        [control::BORDER, spacing::S0, spacing::S0, spacing::S0],
        p.line_soft,
    )
}
