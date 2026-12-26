//! Shared modal shell helpers and dialog dispatcher.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{
    ButtonKind, ButtonSize, Icon, Palette, action_button, control, modal_backdrop, modal_header,
    modal_panel, spacing,
};
use rune::{El, Tx, row, text};

use super::DialogViewport;
use super::about_dialog::about_dialog;
use super::add_account_dialog::add_account_dialog;
use super::create_instance_dialog::create_instance_dialog;
use super::delete_instance_dialog::delete_instance_dialog;
use super::delete_profile_dialog::delete_profile_dialog;
use super::edit_instance_dialog::edit_instance_dialog;
use super::logout_dialog::logout_dialog;
use super::release_notes_dialog::release_notes_dialog;
use crate::state::{Dialog, LessState};

pub(crate) fn dialog(s: &LessState, p: &Palette, overlays: &mut Vec<El>, viewport: DialogViewport) {
    match &s.dialog {
        Dialog::CreateInstance => {
            let mut select_overlays = Vec::new();
            let dialog = create_instance_dialog(s, p, viewport, &mut select_overlays);
            overlays.push(dialog);
            overlays.extend(select_overlays);
        }
        Dialog::EditInstance(_) => {
            let mut select_overlays = Vec::new();
            let dialog = edit_instance_dialog(s, p, viewport, &mut select_overlays);
            overlays.push(dialog);
            overlays.extend(select_overlays);
        }
        Dialog::DeleteInstance(_) => overlays.push(delete_instance_dialog(s, p)),
        Dialog::DeleteProfile(_) => overlays.push(delete_profile_dialog(s, p)),
        Dialog::AddAccount => overlays.push(add_account_dialog(s, p)),
        Dialog::About => overlays.push(about_dialog(s, p)),
        Dialog::LogoutConfirm => overlays.push(logout_dialog(s, p)),
        Dialog::ReleaseNotes => overlays.push(release_notes_dialog(s, p)),
        Dialog::None => {}
    }
}

const DIALOG_WIDTH: f32 = control::DIALOG_SM;
const DIALOG_PADDING: f32 = spacing::S6;
pub(crate) fn dialog_shell(
    p: &Palette,
    key: &'static str,
    title: &str,
    subtitle: &str,
    lang: Lang,
) -> El {
    modal_panel(p, key, DIALOG_WIDTH, DIALOG_PADDING, spacing::S5)
        .label(title)
        .modal(true, |s: &mut LessState| s.close_dialog())
        .child(modal_header(
            p,
            title,
            subtitle,
            "dialog-close",
            i18n::tr(lang, Key::DialogClose),
            |s: &mut LessState, _tx: &mut Tx| s.close_dialog(),
        ))
}

pub(crate) fn dialog_footer(
    p: &Palette,
    lang: Lang,
    submit_key: &'static str,
    submit_label: &str,
    on_submit: impl Fn(&mut LessState, &mut Tx) + 'static,
) -> El {
    dialog_footer_with(
        p,
        lang,
        submit_key,
        submit_label,
        Icon::Plus,
        ButtonKind::Primary,
        on_submit,
    )
}

pub(crate) fn dialog_footer_with(
    p: &Palette,
    lang: Lang,
    submit_key: &'static str,
    submit_label: &str,
    glyph: Icon,
    kind: ButtonKind,
    on_submit: impl Fn(&mut LessState, &mut Tx) + 'static,
) -> El {
    row()
        .w_full()
        .justify_end()
        .gap(spacing::S2)
        .child(action_button(
            p,
            "dialog-cancel",
            i18n::tr(lang, Key::Cancel),
            None,
            ButtonKind::Ghost,
            ButtonSize::Regular,
            |s: &mut LessState, _tx: &mut Tx| s.close_dialog(),
        ))
        .child(action_button(
            p,
            submit_key,
            submit_label,
            Some(glyph),
            kind,
            ButtonSize::Regular,
            on_submit,
        ))
}

pub(crate) fn field_label(p: &Palette, label: &str) -> El {
    text(label).font(text_style::SM_MED).color(p.text)
}

pub(crate) fn caption_label(p: &Palette, label: &str) -> El {
    text(label).font(text_style::CAPTION).color(p.muted)
}

pub(crate) fn finish_dialog(
    p: &Palette,
    lang: Lang,
    mut body: El,
    error: Option<&String>,
    submit_key: &'static str,
    submit_label: &str,
    on_submit: impl Fn(&mut LessState, &mut Tx) + 'static,
) -> El {
    if let Some(error) = error {
        body = body.child(
            text(error.clone())
                .font(text_style::SM_MED)
                .color(p.red_soft),
        );
    }
    body = body.child(dialog_footer(p, lang, submit_key, submit_label, on_submit));
    modal_backdrop(p, body)
}
