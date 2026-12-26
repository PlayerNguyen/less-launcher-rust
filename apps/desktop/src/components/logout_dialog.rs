//! Logout confirmation dialog warning that profile data will be lost.

use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{
    ButtonKind, Icon, Palette, control, icon, modal_backdrop, radius, spacing,
};
use rune::{El, Tx, row, text};

use super::dialog::{dialog_footer_with, dialog_shell};
use crate::state::LessState;

pub(crate) fn logout_dialog(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let account_name = s.active_account().username.clone();
    let title = i18n::tr(lang, Key::LogoutConfirmTitle);
    let subtitle = i18n::tf(
        lang,
        Key::LogoutConfirmSubtitle,
        &[("name", &account_name)],
    );
    let body = row()
        .w_full()
        .items_start()
        .gap(spacing::S2_5)
        .padding(spacing::S3)
        .radius(radius::LG)
        .fill(p.red.alpha(0.08))
        .border(control::BORDER, p.red.alpha(0.30))
        .child(icon(Icon::Alert, 16.0, p.red_soft))
        .child(
            text(i18n::tr(lang, Key::LogoutConfirmBody))
                .key("logout-confirm-body")
                .grow(1.0)
                .min_w(0.0)
                .wrap()
                .font(text_style::SM.lh(18.0))
                .color(p.text),
        );
    let shell = dialog_shell(
        p,
        "dialog-logout-confirm",
        title,
        &subtitle,
        lang,
    )
    .child(body)
    .child(dialog_footer_with(
        p,
        lang,
        "dialog-logout-confirm-submit",
        i18n::tr(lang, Key::LogoutConfirmAction),
        Icon::LogOut,
        ButtonKind::Danger,
        |s: &mut LessState, tx: &mut Tx| s.logout_current_account(tx),
    ));
    modal_backdrop(p, shell)
}
