//! Java profile configuration dialog.

mod actions;
mod downloads;
mod header;
mod installed;
mod installed_actions;
mod missing;

use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{Palette, control, divider, form_field, modal_backdrop, modal_panel, spacing, text_field};
use rune::{El, el, row};

use crate::state::LessState;

/// Renders the Java profile configuration dialog.
///
/// # Arguments
///
/// * `s` - Current launcher state with the open Java profile index and form state.
/// * `p` - Active UI palette.
///
/// # Returns
///
/// The modal backdrop for the dialog, or an empty element when no valid profile is open.
///
/// # Examples
///
/// ```rust,ignore
/// let dialog = java_profile_dialog(&state, &palette);
/// ```
pub fn java_profile_dialog(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let Some(index) = s.java_dialog else {
        return el();
    };
    let Some(profile) = s.java_profiles.get(index) else {
        return el();
    };
    let installed = LessState::java_profile_installed(profile);
    let active = index == s.active_java_profile;
    let status = if installed {
        i18n::tr(lang, Key::SettingsJavaProfileInstalled)
    } else {
        i18n::tr(lang, Key::SettingsJavaProfileMissing)
    };
    let title = {
        let draft = s.java_name.text.trim();
        if draft.is_empty() {
            profile.name.clone()
        } else {
            draft.to_string()
        }
    };
    let subtitle = format!("Java {} · {status}", profile.major);
    let header = header::header(s, p, &title, installed, &subtitle);
    let name_input = text_field(
        p,
        &s.java_name,
        "java-profile-name",
        i18n::tr(lang, Key::SettingsJavaProfileName),
        "Java 21",
        text_style::INPUT_MED,
        |s: &mut LessState| &mut s.java_name,
    );
    let mut shell = modal_panel(
        p,
        "java-profile-dialog",
        control::DIALOG_LG,
        spacing::S5,
        spacing::S4,
    )
    .label(title.clone())
    .modal(true, |s: &mut LessState| s.close_java_profile_dialog())
    .child(header)
    .child(divider(p))
    .child(form_field(
        p,
        i18n::tr(lang, Key::SettingsJavaProfileName),
        None,
        None,
        name_input,
    ));
    let cancel_button = || actions::cancel_button(p, lang);
    let delete_button = actions::delete_button(p, lang, index);
    if installed {
        shell = installed::add_installed_form(shell, s, p, lang);
        shell = installed_actions::add_installed_actions(
            shell,
            p,
            lang,
            index,
            active,
            delete_button,
        );
    } else {
        shell = missing::add_missing_form(shell, s, p, lang, index, profile.major);
        shell = downloads::add_missing_downloads(shell, s, p, lang, index);
        shell = shell.child(divider(p)).child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .gap(spacing::S2)
                .child(delete_button)
                .child(cancel_button()),
        );
    }
    modal_backdrop(p, shell)
}