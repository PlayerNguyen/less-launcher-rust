//! Installed Java profile action footer.

use less_i18n::{self as i18n, Key};
use less_ui::{ButtonKind, ButtonSize, Icon, Palette, action_button, divider, spacing};
use rune::{El, Tx, row};

use super::super::active_badge::active_badge;
use super::actions::cancel_button;
use crate::state::LessState;

/// Appends the active badge or "use" button, delete button, cancel and save actions to the dialog shell.
///
/// # Arguments
///
/// * `shell` - Dialog shell element to append the footer content to.
/// * `p` - Resolved theme palette used for styling.
/// * `lang` - Active UI language for localized labels.
/// * `index` - Index of the Java profile being edited.
/// * `active` - Whether this profile is currently the active one.
/// * `delete_button` - Prebuilt delete action element rendered next to the use button.
///
/// # Returns
///
/// The updated dialog shell element containing the installed profile actions footer.
///
/// # Examples
///
/// ```rust,ignore
/// let shell = add_installed_actions(shell, &palette, state.lang, 0, true, delete_button);
/// ```
pub(super) fn add_installed_actions(
    mut shell: El,
    p: &Palette,
    lang: less_i18n::Lang,
    index: usize,
    active: bool,
    delete_button: El,
) -> El {
    shell = shell
            .child(divider(p))
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .center_y()
                    .gap(spacing::S2)
                    .child(
                        row()
                            .center_y()
                            .gap(spacing::S2)
                            .child(if active {
                                active_badge(p, i18n::tr(lang, Key::SettingsJavaProfileActive))
                            } else {
                                action_button(
                                    p,
                                    "java-profile-use",
                                    i18n::tr(lang, Key::SettingsJavaProfileUse),
                                    Some(Icon::Check),
                                    ButtonKind::Secondary,
                                    ButtonSize::Regular,
                                    move |s: &mut LessState, tx: &mut Tx| {
                                        s.use_java_profile(index, tx)
                                    },
                                )
                            })
                            .child(delete_button),
                    )
                    .child(
                        row()
                            .center_y()
                            .gap(spacing::S2)
                            .child(cancel_button(p, lang))
                            .child(action_button(
                                p,
                                "java-profile-save",
                                i18n::tr(lang, Key::SettingsJavaProfileSave),
                                Some(Icon::Check),
                                ButtonKind::Primary,
                                ButtonSize::Regular,
                                |s: &mut LessState, tx: &mut Tx| s.save_java_profile_dialog(tx),
                            )),
                    ),
            );
    shell
}
