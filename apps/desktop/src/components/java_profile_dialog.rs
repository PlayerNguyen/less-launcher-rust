//! Java profile configuration dialog.

use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{
    ButtonKind, ButtonSize, Icon, IconButtonKind, Palette, action_button, control, divider, dot,
    form_field, icon, icon_button, list_row, modal_backdrop, modal_panel, radius, spacing,
    text_field,
};
use rune::{El, Tx, col, el, row, text, text_input};

use super::active_badge::active_badge;
use super::dialog::field_label;
use super::jre_download_table::jre_download_table;
use crate::state::{LessState, ToastKind};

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

    let header = row()
        .w_full()
        .items_center()
        .justify_between()
        .gap(spacing::S3)
        .child(
            row()
                .center_y()
                .gap(spacing::S3)
                .grow(1.0)
                .min_w(0.0)
                .child(
                    el().size(control::ICON_TILE_LG, control::ICON_TILE_LG)
                        .radius(radius::XL)
                        .center()
                        .fill(p.raised)
                        .border(control::BORDER, p.line_soft)
                        .shrink()
                        .child(icon(Icon::Cpu, 18.0, p.accent_bright)),
                )
                .child(
                    col()
                        .gap(spacing::S0_5)
                        .grow(1.0)
                        .min_w(0.0)
                        .child(
                            text(title.clone())
                                .font(text_style::DIALOG_TITLE)
                                .color(p.text_strong)
                                .truncate(),
                        )
                        .child(
                            row()
                                .center_y()
                                .gap(spacing::S1_5)
                                .child(dot(if installed { p.accent_bright } else { p.amber }, 6.0))
                                .child(text(subtitle).font(text_style::SM).color(p.muted)),
                        ),
                ),
        )
        .child(icon_button(
            p,
            "java-profile-dialog-close",
            i18n::tr(lang, Key::DialogClose),
            Icon::X,
            IconButtonKind::Ghost,
            control::BUTTON_SM,
            |s: &mut LessState, _tx: &mut Tx| s.close_java_profile_dialog(),
        ));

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

    let cancel_button = || {
        action_button(
            p,
            "java-profile-cancel",
            i18n::tr(lang, Key::Cancel),
            None,
            ButtonKind::Ghost,
            ButtonSize::Regular,
            |s: &mut LessState, _tx: &mut Tx| s.close_java_profile_dialog(),
        )
    };
    let delete_button = action_button(
        p,
        "java-profile-delete",
        i18n::tr(lang, Key::SettingsJavaProfileDelete),
        Some(Icon::Trash),
        ButtonKind::Ghost,
        ButtonSize::Regular,
        move |s: &mut LessState, tx: &mut Tx| s.delete_java_profile(index, tx),
    );

    if installed {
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
            )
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
                            .child(cancel_button())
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
    } else {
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
                if major == profile.major {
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
    modal_backdrop(shell)
}
