//! Table of downloadable JRE majors inside the Java profile dialog.

use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{ButtonKind, ButtonSize, Icon, Palette, action_button, divider, spacing};
use rune::{El, Tx, col, el, row, text};

use crate::state::LessState;

/// Builds a table of downloadable JRE majors that are not currently installed.
///
/// # Arguments
///
/// * `s` - Current launcher state used for language, Java profiles and the install root.
/// * `p` - Resolved theme palette used for styling.
///
/// # Returns
///
/// An element containing a header row and one row per downloadable JRE major with a download action.
///
/// # Examples
///
/// ```rust,ignore
/// let table = jre_download_table(&state, &palette);
/// ```
pub(crate) fn jre_download_table(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let provider = less_jre::Adoptium::new();
    let platform = less_jre::JrePlatform::current();
    let mut installed_majors: Vec<u32> = s
        .java_profiles
        .iter()
        .filter(|profile| LessState::java_profile_installed(profile))
        .map(|profile| profile.major)
        .collect();
    for installation in less_jre::scan_java_roots(&[s.jre_install_root()]) {
        if let Some(major) = installation.major
            && !installed_majors.contains(&major)
        {
            installed_majors.push(major);
        }
    }
    let mut table = col()
        .key("jre-download-table")
        .w_full()
        .gap(spacing::S1_5)
        .child(
            row()
                .w_full()
                .center_y()
                .gap(spacing::S2_5)
                .px(spacing::S0_5)
                .child(
                    text(i18n::tr(lang, Key::SettingsJreVersion))
                        .font(text_style::CAPTION)
                        .color(p.faint)
                        .w(74.0),
                )
                .child(
                    text(i18n::tr(lang, Key::SettingsJreUrl))
                        .font(text_style::CAPTION)
                        .color(p.faint)
                        .grow(1.0),
                )
                .child(el().w(spacing::S24)),
        );
    for &major in less_jre::DEFAULT_JRE_MAJORS {
        if installed_majors.contains(&major) {
            continue;
        }
        let url = provider.download_url(major, platform);
        table = table.child(divider(p)).child(
            row()
                .key(format!("jre-row-{major}"))
                .w_full()
                .center_y()
                .gap(spacing::S2_5)
                .child(
                    text(format!("Java {major}"))
                        .font(text_style::mono(11.5, 600.0))
                        .color(p.text_strong)
                        .w(74.0),
                )
                .child(
                    text(url)
                        .font(text_style::mono(10.0, 400.0))
                        .color(p.muted)
                        .grow(1.0)
                        .min_w(0.0)
                        .truncate(),
                )
                .child(action_button(
                    p,
                    format!("jre-download-{major}"),
                    i18n::tr(lang, Key::SettingsJreDownload),
                    Some(Icon::Download),
                    ButtonKind::Secondary,
                    ButtonSize::Small,
                    move |s: &mut LessState, tx: &mut Tx| s.download_jre(major, tx),
                )),
        );
    }
    table
}
