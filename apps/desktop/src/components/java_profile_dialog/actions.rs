//! Shared Java profile dialog buttons.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::{ButtonKind, ButtonSize, Icon, Palette, action_button};
use rune::{El, Tx};

use crate::state::LessState;

/// Renders the Java profile dialog cancel button.
///
/// # Arguments
///
/// * `p` - Active UI palette.
/// * `lang` - Language used for the button label.
///
/// # Returns
///
/// A ghost action button that closes the Java profile dialog.
///
/// # Examples
///
/// ```rust,ignore
/// let button = cancel_button(&palette, lang);
/// ```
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

/// Renders the Java profile dialog delete button for a profile index.
///
/// # Arguments
///
/// * `p` - Active UI palette.
/// * `lang` - Language used for the button label.
/// * `index` - Index of the Java profile to delete when pressed.
///
/// # Returns
///
/// A ghost action button that deletes the specified Java profile.
///
/// # Examples
///
/// ```rust,ignore
/// let button = delete_button(&palette, lang, profile_index);
/// ```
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
