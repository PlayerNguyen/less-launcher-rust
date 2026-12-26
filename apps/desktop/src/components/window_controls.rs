//! Caption buttons (minimize, maximize, close) drawn by the app on Windows/Linux.

use less_i18n::{self as i18n, Key};
use less_ui::{Icon, Palette, spacing};
use rune::{El, Tx, row};

use super::titlebar_icon_button::titlebar_icon_button;
use crate::state::LessState;

pub(crate) fn window_controls(s: &LessState, p: &Palette, maximized: bool) -> El {
    let lang = s.lang;
    row()
        .key("window-controls")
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
        ))
}
