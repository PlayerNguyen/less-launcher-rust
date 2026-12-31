//! Per-profile action dropdown on the onboarding profile picker.

use less_i18n::{self as i18n, Key};
use less_ui::{Icon, Palette, menu_item, popover_panel, scrim, spacing};
use rune::{Align, El, Side, Tx};

use crate::state::{Dialog, LessState};

/// Builds the per-profile action scrim and dropdown menu for onboarding profiles.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the open menu profile id and accounts.
/// * `p` - Resolved theme palette used for styling.
///
/// # Returns
///
/// A vector containing the scrim and menu elements, or an empty vector when the menu is closed
/// or the referenced profile no longer exists.
///
/// # Examples
///
/// ```rust,ignore
/// let overlays = profile_menu(&state, &palette);
/// ```
pub(super) fn profile_menu(s: &LessState, p: &Palette) -> Vec<El> {
    let Some(id) = s.onboarding_profile_menu.clone() else {
        return Vec::new();
    };
    if !s.accounts.iter().any(|account| account.id == id) {
        return Vec::new();
    }
    let lang = s.lang;
    let close = |s: &mut LessState, tx: &mut Tx| {
        s.close_onboarding_profile_menu();
        s.arm_timers(tx);
    };
    let close_scrim = scrim("onboarding-profile-menu-scrim", close);
    let delete_id = id.clone();
    let menu = popover_panel(
        p,
        "onboarding-profile-menu",
        196.0,
        spacing::S1_5,
        spacing::PX,
    )
    .role("menu")
    .label(i18n::tr(lang, Key::OnboardingProfileMore))
    .anchored(
        format!("onboarding-profile-more-{id}"),
        Side::Bottom,
        Align::End,
        spacing::S2,
    )
    .on_escape(close)
    .child(menu_item(
        p,
        "onboarding-profile-delete",
        i18n::tr(lang, Key::ProfileDeletePermanently),
        Icon::Trash,
        true,
        move |s: &mut LessState, tx: &mut Tx| {
            s.close_onboarding_profile_menu();
            s.open_dialog(Dialog::DeleteProfile(delete_id.clone()));
            s.arm_timers(tx);
        },
    ));
    vec![close_scrim, menu]
}
