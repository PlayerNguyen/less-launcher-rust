//! Left navigation sidebar with workspace nav and active account card.

use less_core::Nav;
use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{Icon, Palette, control, icon, radius, spacing};
use rune::{Color, El, Tx, col, el, row, text};

use super::nav_item::nav_item;
use crate::state::LessState;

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

    let toggle = el()
        .key("sidebar-toggle")
        .role("button")
        .label(i18n::tr(
            lang,
            if compact {
                Key::SidebarExpand
            } else {
                Key::SidebarCollapse
            },
        ))
        .focusable(true)
        .w(if compact { 40.0 } else { 28.0 })
        .h(28.0)
        .center()
        .radius(radius::LG)
        .fill(Color::TRANSPARENT)
        .hover(p.card_hover)
        .press(p.raised)
        .on_press(|s: &mut LessState, _tx: &mut Tx| s.sidebar_compact = !s.sidebar_compact)
        .child(icon(
            if compact {
                Icon::PanelLeftOpen
            } else {
                Icon::PanelLeftClose
            },
            15.0,
            p.muted,
        ));

    let header = if compact {
        row().w_full().h(28.0).center().child(toggle)
    } else {
        row()
            .w_full()
            .h(28.0)
            .center_y()
            .justify_between()
            .pl(spacing::S2_5)
            .child(
                text(i18n::tr(lang, Key::SidebarWorkspace))
                    .font(text_style::CAPTION)
                    .color(p.faint),
            )
            .child(toggle)
    };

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
