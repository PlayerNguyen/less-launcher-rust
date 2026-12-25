//! Launch behavior preference cards.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::{Palette, spacing, switch};
use rune::{El, Tx, col};

use super::layout::setting_card;
use crate::state::LessState;

pub(super) fn launch_cards(s: &LessState, p: &Palette, lang: Lang) -> El {
    let auto_switch = switch(
        p,
        s.auto_console,
        i18n::tr(lang, Key::SettingsAutoConsole),
        |s: &mut LessState, tx: &mut Tx| s.toggle_auto_console(tx),
    );
    let verify_switch = switch(
        p,
        s.verify_every_launch,
        i18n::tr(lang, Key::SettingsVerifyEveryLaunch),
        |s: &mut LessState, tx: &mut Tx| s.toggle_verify_every_launch(tx),
    )
    .key("verify-every-launch-switch");
    let launch_card = setting_card(
        p,
        "settings-console-toggle",
        i18n::tr(lang, Key::SettingsAutoConsole),
        i18n::tr(lang, Key::SettingsAutoConsoleHint),
        auto_switch,
    );
    let verify_card = setting_card(
        p,
        "settings-verify-every-launch",
        i18n::tr(lang, Key::SettingsVerifyEveryLaunch),
        i18n::tr(lang, Key::SettingsVerifyEveryLaunchHint),
        verify_switch,
    );
    let launch_cards = col()
        .w_full()
        .gap(spacing::S2)
        .child(launch_card)
        .child(verify_card);
    launch_cards
}
