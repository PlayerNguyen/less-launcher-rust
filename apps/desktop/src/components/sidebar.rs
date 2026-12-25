//! Left navigation sidebar with workspace nav and active account card.

use less_core::Nav;
use less_i18n::{self as i18n, Key};
use less_ui::{Icon, Palette, control, spacing};
use rune::{El, Tx, col};

mod account;
mod account_menu;
mod header;

use super::nav_item::nav_item;
use crate::state::LessState;

/// Renders the sidebar account dropdown menu when it is open.
pub(crate) fn account_menu(s: &LessState, p: &Palette) -> Vec<El> {
    account_menu::menu(s, p)
}

const SIDEBAR_WIDTH: f32 = control::SIDEBAR;
/// On macOS the compact column must fit the native traffic lights (76 pt).
const SIDEBAR_COMPACT_WIDTH: f32 = if cfg!(target_os = "macos") {
    crate::MAC_TRAFFIC_LIGHTS_INSET
} else {
    control::SIDEBAR_COMPACT
};
/// Matches the 1 pt divider plus the 78 pt launch bar at the bottom of the content column.
const SIDEBAR_FOOTER_HEIGHT: f32 = control::SIDEBAR_FOOTER;

pub(crate) fn sidebar_width(compact: bool) -> f32 {
    if compact {
        SIDEBAR_COMPACT_WIDTH
    } else {
        SIDEBAR_WIDTH
    }
}

pub(crate) fn sidebar(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let compact = s.sidebar_compact;
    let nav =
        |key: &'static str, label: &'static str, glyph: Icon, target: Nav, badge: Option<usize>| {
            nav_item(
                p,
                key,
                label,
                glyph,
                s.nav == target,
                badge,
                compact,
                move |s: &mut LessState, _tx: &mut Tx| {
                    s.switch_view(target);
                },
            )
        };
    let account_card = account::account_card(s, p, compact);
    let header = header::header(s, p);

    col()
        .key("sidebar")
        .w(sidebar_width(compact))
        .h_full()
        .shrink_by(0.0)
        .fill(p.panel)
        .border_sides([0.0, control::BORDER, 0.0, 0.0], p.line_soft)
        .instant_changes()
        .justify_between()
        .child(
            col()
                .w_full()
                .padding(spacing::S3)
                .gap(spacing::S0_5)
                .child(header)
                .child(nav(
                    "home",
                    i18n::tr(lang, Key::NavHome),
                    Icon::Home,
                    Nav::Home,
                    None,
                ))
                .child(nav(
                    "instances",
                    i18n::tr(lang, Key::NavInstances),
                    Icon::Layers,
                    Nav::Instances,
                    None,
                ))
                .child(nav(
                    "discover",
                    i18n::tr(lang, Key::NavDiscover),
                    Icon::Compass,
                    Nav::Discover,
                    None,
                ))
                .child(nav(
                    "accounts",
                    i18n::tr(lang, Key::NavAccounts),
                    Icon::Users,
                    Nav::Accounts,
                    None,
                ))
                .child(nav(
                    "console",
                    i18n::tr(lang, Key::NavConsole),
                    Icon::Terminal,
                    Nav::Console,
                    Some(s.logs.len()),
                ))
                .child(nav(
                    "settings",
                    i18n::tr(lang, Key::NavSettings),
                    Icon::Settings,
                    Nav::Settings,
                    None,
                )),
        )
        .child(
            col()
                .key("sidebar-footer")
                .w_full()
                .h(SIDEBAR_FOOTER_HEIGHT)
                .px(spacing::S3)
                .center()
                .border_sides([control::BORDER, 0.0, 0.0, 0.0], p.line_soft)
                .child(account_card),
        )
}