//! Add account dialog (Offline/Microsoft).

use less_core::AccountKind;
use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{
    ButtonKind, ButtonSize, Palette, action_button, dot, form_field, spacing, text_field,
};
use rune::{El, Tx, col, row, text};

use super::dialog::{caption_label, dialog_shell, finish_dialog};
use crate::state::LessState;

/// Builds the add account dialog for configuring Offline or Microsoft accounts.
///
/// # Arguments
///
/// * `s` - Current launcher state providing draft username, account kind, and errors.
/// * `p` - Theme palette used for form styling and kind colors.
///
/// # Returns
///
/// Returns a Rune element rendering the modal add account dialog.
///
/// # Examples
///
/// ```rust,ignore
/// let el = add_account_dialog(&state, &palette);
/// ```
pub(crate) fn add_account_dialog(s: &LessState, p: &Palette) -> El {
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

    let note = match s.draft_account_kind {
        AccountKind::Offline => i18n::tr(lang, Key::AddAccountNoteOffline),
        AccountKind::Microsoft => i18n::tr(lang, Key::AddAccountNoteMicrosoft),
    };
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

    let body = dialog_shell(
        p,
        "dialog-add-account",
        i18n::tr(lang, Key::AddAccountTitle),
        i18n::tr(lang, Key::AddAccountSubtitle),
        lang,
    )
    .child(form_field(
        p,
        i18n::tr(lang, Key::FieldUsername),
        None,
        None,
        username_input,
    ))
    .child(
        col()
            .w_full()
            .gap(spacing::S1_5)
            .child(caption_label(p, i18n::tr(lang, Key::FieldAccountKind)))
            .child(
                row()
                    .center_y()
                    .gap(spacing::S2_5)
                    .child(action_button(
                        p,
                        "draft-account-kind",
                        i18n::account_kind_label(lang, s.draft_account_kind),
                        None,
                        ButtonKind::Secondary,
                        ButtonSize::Regular,
                        |s: &mut LessState, _tx: &mut Tx| s.cycle_draft_account_kind(),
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
            )
            .child(
                text(note)
                    .w_full()
                    .wrap()
                    .font(text_style::SM.lh(18.0))
                    .color(p.muted),
            ),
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
