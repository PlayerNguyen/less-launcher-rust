//! Add account dialog (Offline/Microsoft) dispatcher.

use less_core::AccountKind;
use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{Palette, dot, spacing};
use rune::{El, row, text};

use super::dialog::dialog_shell;
use crate::state::LessState;

mod microsoft;
mod offline;

pub(crate) fn add_account_dialog(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let shell = dialog_shell(
        p,
        "dialog-add-account",
        i18n::tr(lang, Key::AddAccountTitle),
        i18n::tr(lang, Key::AddAccountSubtitle),
        lang,
    );
    match s.draft_account_kind {
        AccountKind::Offline => offline::body(s, p, shell),
        AccountKind::Microsoft => microsoft::body(s, p, shell),
    }
}

pub(super) fn kind_note(s: &LessState) -> String {
    match s.draft_account_kind {
        AccountKind::Offline => i18n::tr(s.lang, Key::AddAccountNoteOffline).to_string(),
        AccountKind::Microsoft => i18n::tr(s.lang, Key::AddAccountNoteMicrosoft).to_string(),
    }
}

pub(super) fn kind_selector(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let (kind_color, kind_text) = match s.draft_account_kind {
        AccountKind::Microsoft => (
            p.accent_bright,
            i18n::account_kind_label(lang, AccountKind::Microsoft),
        ),
        AccountKind::Offline => (
            p.amber,
            i18n::account_kind_label(lang, AccountKind::Offline),
        ),
    };
    let section = rune::col()
        .w_full()
        .gap(spacing::S1_5)
        .child(
            text(i18n::tr(lang, Key::FieldAccountKind))
                .font(text_style::CAPTION)
                .color(p.muted),
        )
        .child(
            row()
                .center_y()
                .gap(spacing::S2_5)
                .child(less_ui::action_button(
                    p,
                    "draft-account-kind",
                    i18n::account_kind_label(lang, s.draft_account_kind),
                    None,
                    less_ui::ButtonKind::Secondary,
                    less_ui::ButtonSize::Regular,
                    |s: &mut LessState, _tx: &mut rune::Tx| s.cycle_draft_account_kind(),
                ))
                .child(
                    row()
                        .center_y()
                        .gap(spacing::S1_5)
                        .child(dot(kind_color, 6.0))
                        .child(
                            text(i18n::tf(
                                lang,
                                Key::AccountKindSwitchHint,
                                &[("kind", kind_text)],
                            ))
                            .font(text_style::CAPTION)
                            .color(p.faint),
                        ),
                ),
        );
    section
}
