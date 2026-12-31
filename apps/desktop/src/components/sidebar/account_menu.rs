//! Sidebar account dropdown menu with About and Log out actions.

use less_i18n::{self as i18n, Key};
use less_ui::{Icon, Palette, divider, menu_item, popover_panel, scrim, spacing};
use rune::{Align, El, Side, Tx};

use crate::state::{Dialog, LessState};

/// Builds the account dropdown menu with About and Log out actions.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the active account and language.
/// * `p` - Resolved color palette for the active theme.
///
/// # Returns
///
/// A vector containing the closing scrim and the anchored menu panel.
///
/// # Examples
///
/// ```rust,ignore
/// let elements = menu(&state, &p);
/// ```
pub(super) fn menu(s: &LessState, p: &Palette) -> Vec<El> {
    let lang = s.lang;
    let account_name = s.active_account().username.clone();
    let close_scrim = scrim("sidebar-account-menu-scrim", |s: &mut LessState, tx: &mut Tx| {
        s.close_sidebar_account_menu();
        s.arm_timers(tx);
    });
    let menu = popover_panel(
        p,
        "sidebar-account-menu",
        202.0,
        spacing::S1_5,
        spacing::PX,
    )
    .role("menu")
    .label(i18n::tf(
        lang,
        Key::SidebarAccountLabel,
        &[("name", &account_name)],
    ))
    .anchored("sidebar-account", Side::Top, Align::Start, spacing::S2)
    .on_escape(|s: &mut LessState, tx: &mut Tx| {
        s.close_sidebar_account_menu();
        s.arm_timers(tx);
    })
    .child(menu_item(
        p,
        "sidebar-account-about",
        i18n::tr(lang, Key::SidebarAccountAbout),
        Icon::Info,
        false,
        |s: &mut LessState, tx: &mut Tx| {
            s.close_sidebar_account_menu();
            s.open_dialog(Dialog::About);
            s.arm_timers(tx);
        },
    ))
    .child(divider(p).key("sidebar-account-menu-divider"))
    .child(menu_item(
        p,
        "sidebar-account-logout",
        i18n::tr(lang, Key::SidebarAccountLogout),
        Icon::LogOut,
        true,
        |s: &mut LessState, tx: &mut Tx| {
            s.close_sidebar_account_menu();
            s.open_dialog(Dialog::LogoutConfirm);
            s.arm_timers(tx);
        },
    ));
    vec![close_scrim, menu]
}
