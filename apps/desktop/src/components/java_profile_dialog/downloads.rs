//! Download progress and available runtime list for missing Java profiles.

use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{ButtonKind, ButtonSize, Icon, Palette, action_button, divider, dot, list_row, spacing};
use rune::{El, Tx, col, row, text};

use crate::state::LessState;

/// Appends download progress and available runtime entries to a missing-profile dialog shell.
///
/// # Arguments
///
/// * `shell` - Dialog shell element to append content to.
/// * `s` - Current launcher state with download job and Java path data.
/// * `p` - Active UI palette.
/// * `lang` - Language used for labels and status text.
/// * `index` - Index of the Java profile being configured.
///
/// # Returns
///
/// The extended dialog shell element.
///
/// # Examples
///
/// ```rust,ignore
/// let shell = add_missing_downloads(shell, &state, &palette, lang, index);
/// ```
pub(super) fn add_missing_downloads(
    mut shell: El,
    s: &LessState,
    p: &Palette,
    lang: less_i18n::Lang,
    index: usize,
) -> El {
        if let Some(job) = &s.java_download
            && job.target == index
        {
            let major = job.major.to_string();
            shell = shell.child(
                row()
                    .key("jre-download-progress")
                    .w_full()
                    .center_y()
                    .gap(spacing::S2)
                    .child(dot(p.amber, 6.0))
                    .child(
                        text(i18n::tf(
                            lang,
                            Key::SettingsJreDownloading,
                            &[("major", &major)],
                        ))
                        .font(text_style::SM)
                        .color(p.amber),
                    ),
            );
        }
        let downloaded = less_jre::scan_java_roots(&[s.jre_install_root()]);
        if !downloaded.is_empty() {
            let mut list = col()
                .key("java-available-runtimes")
                .w_full()
                .gap(spacing::S1_5);
            for (i, installation) in downloaded.into_iter().enumerate() {
                let executable = installation.executable.to_string_lossy().into_owned();
                let label = installation
                    .major
                    .map(|major| format!("Java {major}"))
                    .unwrap_or_else(|| "Java".to_string());
                let path_for_press = std::path::PathBuf::from(executable.clone());
                list = list.child(
                    list_row(p)
                        .key(format!("java-available-{i}"))
                        .padding(spacing::S0)
                        .gap(spacing::S2_5)
                        .child(
                            text(label)
                                .font(text_style::mono(11.5, 600.0))
                                .color(p.text_strong),
                        )
                        .child(
                            text(executable)
                                .font(text_style::mono(10.0, 400.0))
                                .color(p.muted)
                                .grow(1.0)
                                .min_w(0.0)
                                .truncate(),
                        )
                        .child(action_button(
                            p,
                            format!("java-available-use-{i}"),
                            i18n::tr(lang, Key::SettingsJavaProfileUse),
                            Some(Icon::Check),
                            ButtonKind::Secondary,
                            ButtonSize::Small,
                            move |s: &mut LessState, tx: &mut Tx| {
                                s.set_java_path_from_picker(path_for_press.clone(), tx)
                            },
                        )),
                );
            }
            shell = shell.child(divider(p)).child(
                col()
                    .w_full()
                    .gap(spacing::S1_5)
                    .child(
                        text(i18n::tr(lang, Key::SettingsJavaAvailableTitle))
                            .font(text_style::CAPTION)
                            .color(p.faint),
                    )
                    .child(list),
            );
        }
    shell
}
