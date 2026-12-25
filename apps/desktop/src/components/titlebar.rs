//! Title bar: brand, version, ready status and window caption buttons.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{Icon, Palette, control, spacing};
use rune::{El, Tx, el, row, text};

use super::logo_mark::logo_mark;
use super::sidebar::sidebar_width;
use super::status_ready::status_ready;
use super::titlebar_icon_button::titlebar_icon_button;
use crate::state::LessState;

pub(crate) fn titlebar(p: &Palette, lang: Lang, maximized: bool, compact: bool) -> El {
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
        .child(
            row()
                .grow(1.0)
                .min_w(0.0)
                .h_full()
                .pl(spacing::S3)
                .center_y()
                .gap(spacing::S2)
                .child(
                    text(less_version::display())
                        .key("app-version")
                        .font(text_style::mono(10.5, 500.0))
                        .color(p.faint),
                )
                .child(row().w(spacing::S2).h(control::BORDER))
                .child(status_ready(p, lang)),
        );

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
