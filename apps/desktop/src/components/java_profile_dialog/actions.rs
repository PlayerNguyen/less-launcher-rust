//! Shared Java profile dialog buttons.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::{ButtonKind, ButtonSize, Icon, Palette, action_button};
use rune::{El, Tx};

use crate::state::LessState;

pub(super) fn cancel_button(p: &Palette, lang: Lang) -> El {
        action_button(
            p,
            "java-profile-cancel",
            i18n::tr(lang, Key::Cancel),
            None,
            ButtonKind::Ghost,
            ButtonSize::Regular,
            |s: &mut LessState, _tx: &mut Tx| s.close_java_profile_dialog(),
        )
}

pub(super) fn delete_button(p: &Palette, lang: Lang, index: usize) -> El {
    let delete_button = action_button(
        p,
        "java-profile-delete",
        i18n::tr(lang, Key::SettingsJavaProfileDelete),
        Some(Icon::Trash),
        ButtonKind::Ghost,
        ButtonSize::Regular,
        move |s: &mut LessState, tx: &mut Tx| s.delete_java_profile(index, tx),
    );
    delete_button
}
