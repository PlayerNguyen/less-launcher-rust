//! Title bar: brand, contextual nav/update slot and window caption buttons.

use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{Icon, Palette, control, spacing};
use rune::{El, Tx, el, row, text};

use super::logo_mark::logo_mark;
use super::sidebar::sidebar_width;
use super::titlebar_icon_button::titlebar_icon_button;
use super::titlebar_nav::instance_nav;
use super::titlebar_update::update_indicator;
use less_core::Nav;

use crate::state::LessState;

pub(crate) fn titlebar(s: &LessState, p: &Palette, maximized: bool) -> El {
    let lang = s.lang;
    let compact = s.sidebar_compact;
    // On macOS the window keeps AppKit's traffic lights at the leading edge, so the brand
    // leaves room for them and the app doesn't draw its own caption buttons.
    let macos = cfg!(target_os = "macos");
    let brand = if compact {
        let brand = row()
            .key("titlebar-brand")
            .w(sidebar_width(true))
            .h_full()
            .center()
            .shrink_by(0.0)
            .instant_changes();
        if macos {
            // The compact brand column holds the traffic lights; there is no room for the logo.
            brand
        } else {
            brand.child(logo_mark(p, 21.0))
        }
    } else {
        row()
            .key("titlebar-brand")
            .w(sidebar_width(false))
            .h_full()
            .pl(if macos {
                crate::MAC_TRAFFIC_LIGHTS_INSET + 12.0
            } else {
                spacing::S3_5
            })
            .pr(spacing::S2_5)
            .center_y()
            .gap(spacing::S2)
            .shrink_by(0.0)
            .instant_changes()
            .child(logo_mark(p, 21.0))
            .child(
                text("Less Launcher")
                    .font(text_style::BRAND)
                    .color(p.text_strong),
            )
    };

    let mut content = row()
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .pl(spacing::S3)
        .center_y()
        .gap(spacing::S3);
    if s.nav == Nav::InstanceSettings {
        content = content.child(instance_nav(s, p));
    }
    if let Some(indicator) = update_indicator(s, p) {
        content = content.child(indicator);
    }

    let titlebar = row()
        .key("titlebar")
        .w_full()
        .h(control::TITLEBAR)
        .center_y()
        .fill(p.panel)
        .window_drag()
        .child(brand)
        .child(
            el().w(control::BORDER)
                .h(spacing::S3)
                .fill(p.line)
                .a11y_hidden(),
        )
        .child(content);

    if macos {
        titlebar
    } else {
        titlebar.child(
            row()
                .center_y()
                .gap(spacing::S0_5)
                .pr(spacing::S3_5)
                .child(titlebar_icon_button(
                    p,
                    "win-min",
                    i18n::tr(lang, Key::WinMinimize),
                    Icon::Minus,
                    false,
                    |_s: &mut LessState, tx: &mut Tx| {
                        tx.minimize();
                    },
                ))
                .child(titlebar_icon_button(
                    p,
                    "win-max",
                    i18n::tr(
                        lang,
                        if maximized {
                            Key::WinRestore
                        } else {
                            Key::WinMaximize
                        },
                    ),
                    if maximized { Icon::Copy } else { Icon::Square },
                    false,
                    |_s: &mut LessState, tx: &mut Tx| {
                        tx.toggle_maximized();
                    },
                ))
                .child(titlebar_icon_button(
                    p,
                    "win-close",
                    i18n::tr(lang, Key::WinClose),
                    Icon::X,
                    true,
                    |_s: &mut LessState, tx: &mut Tx| {
                        tx.close_window();
                    },
                )),
        )
    }
}
