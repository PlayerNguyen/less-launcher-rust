use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{
    ButtonKind, ButtonSize, Icon, Palette, action_button, control, dot, modal_backdrop, radius,
    spacing,
};
use rune::{El, Tx, col, row, text};

use super::{kind_note, kind_selector};
use crate::components::dialog::finish_dialog;
use crate::components::form_error::error_text;
use crate::state::{LessState, ToastKind};

pub(super) fn body(s: &LessState, p: &Palette, mut shell: El) -> El {
    let lang = s.lang;
    let note = kind_note(s);
    shell = shell
        .child(kind_selector(s, p))
        .child(
            text(note)
                .w_full()
                .wrap()
                .font(text_style::SM.lh(18.0))
                .color(p.muted),
        )
        .child(login_panel(s, p));
    if let Some(error) = &s.dialog_error {
        shell = shell.child(error_text(p, "dialog-add-account-error", error));
    }
    if s.microsoft_login.is_some() {
        let footer = row().w_full().justify_end().child(action_button(
            p,
            "microsoft-login-cancel",
            i18n::tr(lang, Key::MicrosoftSignInCancel),
            None,
            ButtonKind::Ghost,
            ButtonSize::Regular,
            |s: &mut LessState, tx: &mut Tx| s.cancel_microsoft_login(tx),
        ));
        return modal_backdrop(p, shell.child(footer));
    }
    finish_dialog(
        p,
        lang,
        shell,
        None,
        "dialog-add-account-submit",
        i18n::tr(lang, Key::MicrosoftSignInSubmit),
        |s: &mut LessState, tx: &mut Tx| s.submit_add_account(tx),
    )
}

fn login_panel(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let mut panel = col()
        .key("microsoft-login-panel")
        .w_full()
        .gap(spacing::S2_5)
        .padding(spacing::S4)
        .radius(radius::LG)
        .fill(p.accent_soft)
        .border(control::BORDER, p.accent_line);
    if s.microsoft_login.is_none() {
        return panel;
    }
    let status = if s.microsoft_login_code.is_some() {
        i18n::tr(lang, Key::MicrosoftSignInWaiting)
    } else {
        i18n::tr(lang, Key::MicrosoftSignInRequesting)
    };
    panel = panel.child(
        row()
            .center_y()
            .gap(spacing::S2)
            .child(dot(p.accent_bright, 6.0))
            .child(
                text(status)
                    .key("microsoft-login-status")
                    .font(text_style::SM_MED)
                    .color(p.text),
            ),
    );
    let Some(device) = &s.microsoft_login_code else {
        return panel;
    };
    let user_code = device.user_code.clone();
    let copy_code = user_code.clone();
    let verification_uri = device.verification_uri.clone();
    let open_uri = verification_uri.clone();
    panel
        .child(
            text(i18n::tr(lang, Key::MicrosoftSignInHelp))
                .w_full()
                .wrap()
                .font(text_style::SM.lh(18.0))
                .color(p.muted),
        )
        .child(
            text(i18n::tr(lang, Key::MicrosoftSignInCodeLabel))
                .font(text_style::CAPTION)
                .color(p.muted),
        )
        .child(
            text(user_code)
                .key("microsoft-login-code")
                .font(text_style::mono(22.0, 700.0))
                .color(p.text_strong),
        )
        .child(
            text(verification_uri)
                .key("microsoft-login-url")
                .font(text_style::SM)
                .color(p.accent_bright),
        )
        .child(
            row()
                .gap(spacing::S2)
                .child(action_button(
                    p,
                    "microsoft-login-copy",
                    i18n::tr(lang, Key::MicrosoftSignInCopy),
                    Some(Icon::Copy),
                    ButtonKind::Secondary,
                    ButtonSize::Small,
                    move |s: &mut LessState, tx: &mut Tx| {
                        tx.copy(copy_code.clone());
                        s.toast(
                            i18n::tr(s.lang, Key::MicrosoftSignInCopied),
                            ToastKind::Info,
                        );
                    },
                ))
                .child(action_button(
                    p,
                    "microsoft-login-open",
                    i18n::tr(lang, Key::MicrosoftSignInOpen),
                    None,
                    ButtonKind::Secondary,
                    ButtonSize::Small,
                    move |_s: &mut LessState, tx: &mut Tx| {
                        let _ = tx.open_url_redacted(&open_uri);
                    },
                )),
        )
}
