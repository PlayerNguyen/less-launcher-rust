//! Saved profile list on onboarding with row click and action menu trigger.

use less_core::Account;
use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{
    Icon, IconButtonKind, Palette, card, control, divider, icon_button, list_row, radius, spacing,
};
use rune::{El, Tx, col, el, row, text};

use super::super::account_bits::account_tile;
use crate::state::LessState;

/// Builds the saved profile picker card listing existing accounts or an empty state.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the saved accounts.
/// * `p` - Resolved theme palette used for styling.
///
/// # Returns
///
/// A column element containing the picker title and account list card.
///
/// # Examples
///
/// ```rust,ignore
/// let picker = profile_picker(&state, &palette);
/// ```
pub(super) fn profile_picker(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let mut list = card(p)
        .key("onboarding-profiles")
        .w_full()
        .clip_rounded(radius::R2XL);
    if s.accounts.is_empty() {
        list = list.child(
            el().key("onboarding-profiles-empty")
                .w_full()
                .padding(spacing::S5)
                .center()
                .child(
                    text(i18n::tr(lang, Key::OnboardingProfilesEmpty))
                        .font(text_style::SM)
                        .color(p.muted),
                ),
        );
    } else {
        for (idx, account) in s.accounts.iter().enumerate() {
            if idx > 0 {
                list = list.child(divider(p));
            }
            list = list.child(profile_row(s, p, idx, account));
        }
    }
    col()
        .w_full()
        .gap(spacing::S2)
        .child(
            text(i18n::tr(lang, Key::OnboardingProfilesTitle))
                .font(text_style::SM_MED)
                .color(p.text),
        )
        .child(list)
}

/// Builds a single onboarding profile row with an open action and overflow menu button.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the active language.
/// * `p` - Resolved theme palette used for styling.
/// * `idx` - Index of the account in the saved accounts list.
/// * `account` - Account rendered in this row.
///
/// # Returns
///
/// A list row element for the account.
///
/// # Examples
///
/// ```rust,ignore
/// let row = profile_row(&state, &palette, 0, &state.accounts[0]);
/// ```
fn profile_row(s: &LessState, p: &Palette, idx: usize, account: &Account) -> El {
    let lang = s.lang;
    let open_label = i18n::tf(
        lang,
        Key::OnboardingProfileOpenLabel,
        &[("name", &account.username)],
    );
    let menu_id = account.id.clone();
    list_row(p)
        .key(format!("onboarding-profile-row-{}", account.id))
        .padding(spacing::S2)
        .gap(spacing::S2)
        .radius(radius::NONE)
        .fill(p.card)
        .child(
            row()
                .key(format!("onboarding-profile-{}", account.id))
                .role("button")
                .label(open_label)
                .focusable(true)
                .grow(1.0)
                .min_w(0.0)
                .center_y()
                .gap(spacing::S3)
                .padding(spacing::S1)
                .radius(radius::LG)
                .hover(p.card_hover)
                .press(p.raised_2)
                .on_press(move |s: &mut LessState, tx: &mut Tx| {
                    s.choose_profile_from_onboarding(idx, tx)
                })
                .child(account_tile(
                    p,
                    account,
                    control::ICON_TILE,
                    radius::LG,
                    11.0,
                ))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(spacing::S0_5)
                        .child(
                            text(account.username.clone())
                                .font(text_style::SM_MED)
                                .color(p.text_strong)
                                .truncate(),
                        )
                        .child(
                            text(i18n::account_kind_label(lang, account.kind))
                                .font(text_style::CAPTION)
                                .color(p.muted)
                                .truncate(),
                        ),
                ),
        )
        .child(icon_button(
            p,
            format!("onboarding-profile-more-{}", account.id),
            i18n::tr(lang, Key::OnboardingProfileMore),
            Icon::Ellipsis,
            IconButtonKind::Ghost,
            28.0,
            move |s: &mut LessState, tx: &mut Tx| {
                s.toggle_onboarding_profile_menu(&menu_id);
                s.arm_timers(tx);
            },
        ))
}
