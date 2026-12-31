//! Missing Java profile selector and download table.

use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{ButtonKind, ButtonSize, Palette, action_button, divider, spacing};
use rune::{El, Tx, col, row, text};

use super::super::dialog::field_label;
use super::super::jre_download_table::jre_download_table;
use crate::state::LessState;

/// Appends the Java major selector, auto-detect row and JRE download table for a missing profile.
///
/// # Arguments
///
/// * `shell` - Dialog shell element to append the form content to.
/// * `s` - Current launcher state used to render installed and downloadable Java versions.
/// * `p` - Resolved theme palette used for styling.
/// * `lang` - Active UI language for localized labels.
/// * `index` - Index of the Java profile being configured.
/// * `profile_major` - Currently selected Java major version for the profile.
///
/// # Returns
///
/// The updated dialog shell element containing the missing-profile form.
///
/// # Examples
///
/// ```rust,ignore
/// let shell = add_missing_form(shell, &state, &palette, state.lang, 1, 21);
/// ```
pub(super) fn add_missing_form(
    mut shell: El,
    s: &LessState,
    p: &Palette,
    lang: less_i18n::Lang,
    index: usize,
    profile_major: u32,
) -> El {
        let mut major_row = row()
            .key("java-profile-major-selector")
            .w_full()
            .center_y()
            .gap(spacing::S2);
        for &major in less_jre::DEFAULT_JRE_MAJORS {
            major_row = major_row.child(action_button(
                p,
                format!("java-major-{major}"),
                format!("Java {major}"),
                None,
                if major == profile_major {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Secondary
                },
                ButtonSize::Small,
                move |s: &mut LessState, tx: &mut Tx| s.set_java_profile_major(index, major, tx),
            ));
        }
        shell = shell
            .child(divider(p))
            .child(
                col()
                    .w_full()
                    .gap(spacing::S1_5)
                    .child(field_label(
                        p,
                        i18n::tr(lang, Key::SettingsJavaProfileMajor),
                    ))
                    .child(major_row),
            )
            .child(
                col()
                    .w_full()
                    .gap(spacing::S2_5)
                    .child(
                        row()
                            .w_full()
                            .center_y()
                            .justify_between()
                            .gap(spacing::S2)
                            .child(
                                text(i18n::tr(lang, Key::SettingsJreHint))
                                    .grow(1.0)
                                    .min_w(0.0)
                                    .wrap()
                                    .font(text_style::SM.lh(18.0))
                                    .color(p.muted),
                            )
                            .child(action_button(
                                p,
                                "java-detect",
                                i18n::tr(lang, Key::SettingsAutoDetect),
                                None,
                                ButtonKind::Secondary,
                                ButtonSize::Regular,
                                |s: &mut LessState, tx: &mut Tx| s.detect_java_for_dialog(tx),
                            )),
                    )
                    .child(jre_download_table(s, p)),
            );
    shell
}
