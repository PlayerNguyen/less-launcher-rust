//! Accounts view: switch active account and add Offline/Microsoft accounts.

use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{
    ButtonKind, ButtonSize, Icon, Palette, action_button, card, control, divider, dot, list_row,
    radius, spacing,
};
use rune::{El, Tx, col, el, row, text};

use super::account_bits::{account_meta, account_tile};
use crate::state::{Dialog, LessState};
use less_ui::section_header;

/// Builds the accounts view listing stored accounts and an add-account action.
///
/// # Arguments
///
/// * `s` - Current launcher state containing accounts and the active account index.
/// * `p` - Theme palette used for styling cards, rows, and buttons.
///
/// # Returns
///
/// Returns a Rune element rendering the full accounts view.
///
/// # Examples
///
/// ```rust,ignore
/// // Inside the main view renderer for the Accounts tab.
/// let el = view(&state, &palette);
/// ```
pub fn view(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let mut list = card(p)
        .key("accounts-card")
        .w_full()
        .clip_rounded(radius::R2XL);
    for (idx, acc) in s.accounts.iter().enumerate() {
        if idx > 0 {
            list = list.child(divider(p));
        }
        list = list.child(account_row(s, p, idx, acc));
    }
    if s.accounts.is_empty() {
        list = list.child(
            el().w_full().padding(spacing::S6).center().child(
                text(i18n::tr(lang, Key::AccountsEmpty))
                    .font(text_style::SM)
                    .color(p.muted),
            ),
        );
    }

    col()
        .key("view-accounts")
        .w_full()
        .max_w(control::ACCOUNTS_MAX)
        .gap(spacing::S5)
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(spacing::S4)
                .child(section_header(
                    p,
                    i18n::tr(lang, Key::AccountsTitle),
                    i18n::tr(lang, Key::AccountsSubtitle),
                ))
                .child(action_button(
                    p,
                    "account-add",
                    i18n::tr(lang, Key::AccountsAdd),
                    Some(Icon::UserPlus),
                    ButtonKind::Secondary,
                    ButtonSize::Regular,
                    |s: &mut LessState, tx: &mut Tx| {
                        s.open_dialog(Dialog::AddAccount);
                        s.arm_timers(tx);
                    },
                )),
        )
        .child(list)
}

/// Builds a single selectable account row with an active-state indicator.
///
/// # Arguments
///
/// * `s` - Current launcher state providing language and active account index.
/// * `p` - Theme palette used for row colors and avatar styling.
/// * `idx` - Index of the account within `s.accounts`.
/// * `acc` - Account represented by this row.
///
/// # Returns
///
/// Returns a Rune element rendering the account row and its trailing state label.
///
/// # Examples
///
/// ```rust,ignore
/// let row = account_row(&state, &palette, 0, &state.accounts[0]);
/// ```
fn account_row(s: &LessState, p: &Palette, idx: usize, acc: &less_core::Account) -> El {
    let lang = s.lang;
    let active = idx == s.active_account;
    let trailing: El = if active {
        row()
            .center_y()
            .gap(spacing::S1_5)
            .child(dot(p.accent_bright, 6.0))
            .child(
                text(i18n::tr(lang, Key::AccountsActive))
                    .font(text_style::SM_MED)
                    .color(p.accent_bright),
            )
    } else {
        row().child(
            text(i18n::tr(lang, Key::AccountsChoose))
                .font(text_style::SM)
                .color(p.faint),
        )
    };

    list_row(p)
        .key(format!("account-card-{}", acc.id))
        .role("button")
        .label(i18n::tf(
            lang,
            Key::AccountsUseLabel,
            &[("name", &acc.username)],
        ))
        .focusable(true)
        .padding(spacing::S4)
        .gap(spacing::S3)
        .radius(radius::NONE)
        .justify_between()
        .fill(if active { p.card_hover } else { p.card })
        .on_press(move |s: &mut LessState, tx: &mut Tx| s.switch_account(idx, tx))
        .child(
            row()
                .center_y()
                .gap(spacing::S3)
                .grow(1.0)
                .min_w(0.0)
                .child(account_tile(
                    p,
                    acc,
                    control::ICON_TILE_LG,
                    radius::XL,
                    12.0,
                ))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(spacing::S0_5)
                        .child(
                            text(acc.username.clone())
                                .font(text_style::BASE_SEMIBOLD)
                                .color(p.text_strong)
                                .truncate(),
                        )
                        .child(
                            text(account_meta(lang, acc))
                                .font(text_style::SM)
                                .color(p.muted)
                                .truncate(),
                        ),
                ),
        )
        .child(trailing)
}
