//! Sidebar active account card.

use less_core::Nav;
use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{Icon, Palette, control, icon, radius, spacing};
use rune::{Color, El, Tx, col, el, row, text};

use crate::state::LessState;

pub(super) fn account_card(s: &LessState, p: &Palette, compact: bool) -> El {
    let lang = s.lang;
    let account = s.active_account();
    let initials = account.initials();
    let account_label = i18n::tf(
        lang,
        Key::SidebarAccountLabel,
        &[("name", &account.username)],
    );
    let avatar = || {
        el().size(control::AVATAR, control::AVATAR)
            .radius(radius::LG)
            .center()
            .fill(p.raised)
            .border(control::BORDER, p.line)
            .shrink()
            .child(
                text(initials.clone())
                    .font(text_style::mono(10.5, 600.0))
                    .color(p.accent_bright)
                    .a11y_hidden(),
            )
    };
    let go_accounts = |s: &mut LessState, _tx: &mut Tx| s.switch_view(Nav::Accounts);
    let account_card = if compact {
        el().key("sidebar-account")
            .role("button")
            .label(account_label)
            .focusable(true)
            .size(40.0, 38.0)
            .center()
            .radius(radius::LG)
            .fill(Color::TRANSPARENT)
            .hover(p.card_hover)
            .press(p.raised)
            .on_press(go_accounts)
            .child(avatar())
    } else {
        row()
            .key("sidebar-account")
            .role("button")
            .label(account_label)
            .focusable(true)
            .w_full()
            .padding(spacing::S2)
            .gap(spacing::S2_5)
            .center_y()
            .radius(radius::LG)
            .fill(Color::TRANSPARENT)
            .hover(p.card_hover)
            .press(p.raised)
            .on_press(go_accounts)
            .child(avatar())
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(spacing::PX)
                    .child(
                        text(account.username.clone())
                            .font(text_style::SM_MED)
                            .color(p.text)
                            .truncate()
                            .a11y_hidden(),
                    )
                    .child(
                        text(i18n::account_kind_label(lang, account.kind))
                            .font(text_style::CAPTION)
                            .color(p.faint)
                            .truncate()
                            .a11y_hidden(),
                    ),
            )
            .child(icon(Icon::ChevronRight, 14.0, p.dim))
    };
    account_card
}
