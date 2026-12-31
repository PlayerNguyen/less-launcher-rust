//! Permanent profile deletion confirmation dialog.

use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{
    ButtonKind, Icon, Palette, control, divider, icon, modal_backdrop, radius, spacing,
};
use rune::{El, Tx, col, row, text};

use super::account_bits::{account_meta, account_tile};
use super::dialog::{dialog_footer_with, dialog_shell};
use crate::state::{Dialog, LessState};

/// Renders the permanent profile deletion confirmation dialog when it is open.
///
/// # Arguments
///
/// * `s` - Current launcher state containing the dialog and account data.
/// * `p` - Active UI palette.
///
/// # Returns
///
/// The modal backdrop element for the dialog, or an empty element when the dialog is not open
/// or the target account is missing.
///
/// # Examples
///
/// ```rust,ignore
/// let element = delete_profile_dialog(&state, &palette);
/// ```
pub(crate) fn delete_profile_dialog(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let Dialog::DeleteProfile(id) = &s.dialog else {
        return rune::el();
    };
    let Some(account) = s.accounts.iter().find(|account| account.id == *id) else {
        return rune::el();
    };
    let title = i18n::tr(lang, Key::DeleteProfileTitle);
    let subtitle = i18n::tr(lang, Key::DeleteProfileSubtitle);
    let summary = row()
        .w_full()
        .padding(spacing::S2_5)
        .center_y()
        .gap(spacing::S3)
        .radius(radius::LG)
        .fill(p.panel)
        .border(control::BORDER, p.line_soft)
        .child(account_tile(
            p,
            account,
            control::AVATAR_LG,
            radius::XL,
            12.0,
        ))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(spacing::S0_5)
                .child(
                    text(account.username.clone())
                        .font(text_style::BASE_SEMIBOLD)
                        .color(p.text_strong)
                        .truncate(),
                )
                .child(
                    text(account_meta(lang, account))
                        .font(text_style::CAPTION)
                        .color(p.muted)
                        .truncate(),
                ),
        );
    let body = i18n::tf(
        lang,
        Key::DeleteProfileBody,
        &[("name", &account.username)],
    );
    let warning = row()
        .w_full()
        .items_start()
        .gap(spacing::S2_5)
        .padding(spacing::S3)
        .radius(radius::LG)
        .fill(p.red.alpha(0.08))
        .border(control::BORDER, p.red.alpha(0.30))
        .child(icon(Icon::Alert, 16.0, p.red_soft))
        .child(
            text(body)
                .key("delete-profile-body")
                .grow(1.0)
                .min_w(0.0)
                .wrap()
                .font(text_style::SM.lh(18.0))
                .color(p.text),
        );
    let shell = dialog_shell(p, "dialog-delete-profile", title, &subtitle, lang)
        .child(summary)
        .child(divider(p))
        .child(warning)
        .child(dialog_footer_with(
            p,
            lang,
            "dialog-delete-profile-confirm",
            i18n::tr(lang, Key::DeleteProfileConfirm),
            Icon::Trash,
            ButtonKind::Danger,
            |s: &mut LessState, tx: &mut Tx| s.confirm_delete_profile(tx),
        ));
    modal_backdrop(p, shell)
}
