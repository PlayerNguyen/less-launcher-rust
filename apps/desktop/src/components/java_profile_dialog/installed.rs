//! Installed Java profile form sections.

use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{
    ButtonKind, ButtonSize, Icon, IconButtonKind, Palette, action_button, control, divider,
    icon_button, radius, spacing,
};
use rune::{El, Tx, col, row, text, text_input};

use super::super::dialog::field_label;
use crate::state::{LessState, ToastKind};

/// Appends the Java path and JVM argument controls to an installed-profile dialog shell.
///
/// # Arguments
///
/// * `shell` - Dialog shell element to extend.
/// * `s` - Current launcher state holding the Java path and JVM argument text.
/// * `p` - Active UI palette.
/// * `lang` - Language used for labels and placeholders.
///
/// # Returns
///
/// The extended dialog shell element.
///
/// # Examples
///
/// ```rust,ignore
/// let shell = add_installed_form(shell, &state, &palette, lang);
/// ```
pub(super) fn add_installed_form(
    mut shell: El,
    s: &LessState,
    p: &Palette,
    lang: less_i18n::Lang,
) -> El {
        let current_path = s.java_path.text.trim().to_string();
        let path_display = row()
            .key("java-path-display")
            .h(control::FIELD)
            .px(spacing::S3)
            .grow(1.0)
            .min_w(0.0)
            .center_y()
            .radius(radius::LG)
            .fill(p.field)
            .border(control::BORDER, p.line)
            .child(
                text(if current_path.is_empty() {
                    i18n::tr(lang, Key::SettingsJavaProfilePath).to_string()
                } else {
                    current_path
                })
                .font(text_style::mono(12.0, 400.0))
                .color(if s.java_path.text.trim().is_empty() {
                    p.faint
                } else {
                    p.text
                })
                .grow(1.0)
                .min_w(0.0)
                .truncate(),
            );
        let browse_button = icon_button(
            p,
            "java-path-browse",
            i18n::tr(lang, Key::SettingsJavaProfileBrowse),
            Icon::FolderOpen,
            IconButtonKind::Field,
            control::FIELD,
            |s: &mut LessState, tx: &mut Tx| {
                let title = i18n::tr(s.lang, Key::SettingsJavaProfileBrowse).to_string();
                let mut options = rune::FileDialogOptions {
                    title,
                    ..Default::default()
                };
                options = options.add_to_recent(false);
                if cfg!(target_os = "windows") {
                    options = options.filter("Java", &["exe"]);
                }
                tx.open_file(options, |s: &mut LessState, result, tx| match result {
                    Ok(Some(path)) => s.set_java_path_from_picker(path, tx),
                    Ok(None) => {}
                    Err(error) => {
                        let message = i18n::tf(
                            s.lang,
                            Key::SettingsJavaProfileBrowseFailed,
                            &[("error", &error.to_string())],
                        );
                        s.add_log(less_core::LogLevel::Error, format!("[System] {message}"));
                        s.toast(message, ToastKind::Warning);
                        s.arm_timers(tx);
                    }
                });
            },
        );
        let jvm_input = text_input(&s.jvm_args, text_style::mono(12.0, 400.0))
            .key("jvm-args")
            .label(i18n::tr(lang, Key::SettingsJvmArgs))
            .placeholder("-XX:+UseG1GC ...", p.faint)
            .color(p.text)
            .w_full()
            .h(spacing::S24)
            .px(spacing::S3)
            .py(spacing::S2_5)
            .radius(radius::LG)
            .fill(p.field)
            .border(control::BORDER, p.line)
            .focus_border(p.accent_bright)
            .on_edit(|s: &mut LessState| &mut s.jvm_args);

        shell = shell
            .child(divider(p))
            .child(
                col()
                    .w_full()
                    .gap(spacing::S2)
                    .child(
                        row()
                            .w_full()
                            .center_y()
                            .justify_between()
                            .gap(spacing::S2)
                            .child(field_label(p, i18n::tr(lang, Key::SettingsJavaProfilePath)))
                            .child(action_button(
                                p,
                                "java-detect",
                                i18n::tr(lang, Key::SettingsAutoDetect),
                                None,
                                ButtonKind::Ghost,
                                ButtonSize::Small,
                                |s: &mut LessState, tx: &mut Tx| s.detect_java_for_dialog(tx),
                            )),
                    )
                    .child(
                        row()
                            .w_full()
                            .center_y()
                            .gap(spacing::S2)
                            .child(path_display)
                            .child(browse_button),
                    ),
            )
            .child(divider(p))
            .child(
                col()
                    .w_full()
                    .gap(spacing::S2)
                    .child(
                        row()
                            .w_full()
                            .center_y()
                            .justify_between()
                            .child(field_label(p, i18n::tr(lang, Key::SettingsJvmArgs)))
                            .child(
                                text(i18n::tr(lang, Key::SettingsJvmAuto))
                                    .font(text_style::CAPTION)
                                    .color(p.faint),
                            ),
                    )
                    .child(jvm_input),
            );
    shell
}
