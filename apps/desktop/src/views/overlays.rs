//! Overlays: instance picker popup, modal dialogs and toast stack.

use less_core::AccountKind;
use less_i18n::{self as i18n, Key, Lang};
use less_instance::{ARG_INSTANCE_NAME, WizardArgumentKind, available_providers, find_provider};
use less_ui::text_style;
use less_ui::{
    ButtonKind, ButtonSize, Icon, IconButtonKind, Palette, SelectOption, SelectSpec, action_button,
    control, divider, dot, elevation, form_field, icon, icon_button, list_row, modal_backdrop,
    modal_header, modal_panel, popover_panel, radius, scrim, select_overlays, select_trigger,
    spacing, text_field,
};
use rune::{Align, Color, El, Side, Tx, col, el, row, text, text_input};

use crate::state::{Dialog, LessState, ToastKind};
use crate::widgets::{active_badge, instance_summary};

pub fn instance_menu(s: &LessState, p: &Palette) -> Vec<El> {
    let lang = s.lang;
    let close_scrim = scrim("menu-scrim", |s: &mut LessState, tx: &mut Tx| {
        s.instance_menu_open = false;
        s.arm_timers(tx);
    });

    let mut menu = popover_panel(p, "instance-menu", 340.0, spacing::S1_5, spacing::PX)
        .role("menu")
        .label(i18n::tr(lang, Key::LaunchSelectInstance))
        .anchored("instance-trigger", Side::Top, Align::Start, spacing::S2)
        .on_escape(|s: &mut LessState, tx: &mut Tx| {
            s.instance_menu_open = false;
            s.arm_timers(tx);
        })
        .child(
            text(i18n::tr(lang, Key::LaunchSelectInstance))
                .font(text_style::CAPTION)
                .color(p.faint)
                .px(spacing::S2_5)
                .pt(spacing::S2)
                .pb(spacing::S1),
        );

    if s.instances.is_empty() {
        menu = menu.child(
            row()
                .key("menu-empty")
                .w_full()
                .padding(spacing::S2_5)
                .child(
                    text(i18n::tr(lang, Key::QuickEmpty))
                        .font(text_style::SM)
                        .color(p.muted),
                ),
        );
    }

    for inst in &s.instances {
        let selected = inst.id == s.selected_instance;
        let id = inst.id.clone();
        let hue = p.loader_color(inst.loader);
        menu = menu.child(
            list_row(p)
                .key(format!("menu-instance-{}", inst.id))
                .role("button")
                .label(i18n::tf(
                    lang,
                    Key::SelectInstanceLabel,
                    &[("name", &inst.name)],
                ))
                .focusable(true)
                .padding(spacing::S2_5)
                .gap(spacing::S2_5)
                .justify_between()
                .fill(if selected {
                    p.raised
                } else {
                    Color::TRANSPARENT
                })
                .on_press(move |s: &mut LessState, tx: &mut Tx| s.select_instance(&id, tx))
                .child(instance_summary(
                    p,
                    &inst.name,
                    &format!(
                        "{}  ·  MC {}  ·  {} GB",
                        i18n::loader_label(lang, inst.loader),
                        inst.version,
                        inst.ram_gb
                    ),
                    selected,
                    hue,
                    30.0,
                    14.0,
                ))
                .children(selected.then(|| icon(Icon::Check, 15.0, p.accent_bright))),
        );
    }
    vec![close_scrim, menu]
}

/// Pushes the active dialog (and any popup overlays such as an open wizard select) into
/// `overlays`.
pub fn dialog(s: &LessState, p: &Palette, overlays: &mut Vec<El>) {
    match s.dialog {
        Dialog::CreateInstance => {
            let mut select_overlays = Vec::new();
            let dialog = create_instance_dialog(s, p, &mut select_overlays);
            overlays.push(dialog);
            overlays.extend(select_overlays);
        }
        Dialog::AddAccount => overlays.push(add_account_dialog(s, p)),
        Dialog::None => {}
    }
}

const DIALOG_WIDTH: f32 = control::DIALOG_SM;
const DIALOG_PADDING: f32 = spacing::S6;
const DIALOG_INNER_WIDTH: f32 = DIALOG_WIDTH - DIALOG_PADDING * 2.0;

fn dialog_shell(p: &Palette, key: &'static str, title: &str, subtitle: &str, lang: Lang) -> El {
    modal_panel(p, key, DIALOG_WIDTH, DIALOG_PADDING, spacing::S5)
        .label(title)
        .modal(true, |s: &mut LessState| s.close_dialog())
        .child(modal_header(
            p,
            title,
            subtitle,
            "dialog-close",
            i18n::tr(lang, Key::DialogClose),
            |s: &mut LessState, _tx: &mut Tx| s.close_dialog(),
        ))
}

fn dialog_footer(
    p: &Palette,
    lang: Lang,
    submit_key: &'static str,
    submit_label: &str,
    on_submit: impl Fn(&mut LessState, &mut Tx) + 'static,
) -> El {
    row()
        .w_full()
        .justify_end()
        .gap(spacing::S2)
        .child(action_button(
            p,
            "dialog-cancel",
            i18n::tr(lang, Key::Cancel),
            None,
            ButtonKind::Ghost,
            ButtonSize::Regular,
            |s: &mut LessState, _tx: &mut Tx| s.close_dialog(),
        ))
        .child(action_button(
            p,
            submit_key,
            submit_label,
            Some(Icon::Plus),
            ButtonKind::Primary,
            ButtonSize::Regular,
            on_submit,
        ))
}

fn field_label(p: &Palette, label: &str) -> El {
    text(label).font(text_style::SM_MED).color(p.text)
}

fn caption_label(p: &Palette, label: &str) -> El {
    text(label).font(text_style::CAPTION).color(p.muted)
}

fn finish_dialog(
    p: &Palette,
    lang: Lang,
    mut body: El,
    error: Option<&String>,
    submit_key: &'static str,
    submit_label: &str,
    on_submit: impl Fn(&mut LessState, &mut Tx) + 'static,
) -> El {
    if let Some(error) = error {
        body = body.child(
            text(error.clone())
                .font(text_style::SM_MED)
                .color(p.red_soft),
        );
    }
    body = body.child(dialog_footer(p, lang, submit_key, submit_label, on_submit));
    modal_backdrop(body)
}

fn create_instance_dialog(s: &LessState, p: &Palette, wizard_overlays: &mut Vec<El>) -> El {
    let lang = s.lang;
    let providers = available_providers();
    let selected_provider =
        find_provider(&s.wizard_provider).or_else(|| providers.first().copied());

    let mut provider_buttons = row().w_full().gap(spacing::S2);
    for provider in providers {
        let provider_id = provider.id().to_string();
        let selected = selected_provider.is_some_and(|selected| selected.id() == provider.id());
        provider_buttons = provider_buttons.child(
            action_button(
                p,
                format!("wizard-provider-{}", provider.id()),
                i18n::provider_label(lang, provider.id()),
                Some(Icon::Box),
                if selected {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Secondary
                },
                ButtonSize::Regular,
                move |s: &mut LessState, _tx: &mut Tx| {
                    s.select_wizard_provider(&provider_id);
                },
            )
            .grow(1.0),
        );
    }

    let mut body = dialog_shell(
        p,
        "dialog-create-instance",
        i18n::tr(lang, Key::CreateInstanceTitle),
        i18n::tr(lang, Key::CreateInstanceSubtitle),
        lang,
    )
    .child(
        col()
            .w_full()
            .gap(spacing::S1_5)
            .child(field_label(p, i18n::tr(lang, Key::FieldInstanceProvider)))
            .child(provider_buttons),
    );

    if let Some(provider) = selected_provider {
        let provider_desc = i18n::provider_description(lang, provider.id());
        body = body.child(
            text(provider_desc)
                .w_full()
                .wrap()
                .font(text_style::SM.lh(18.0))
                .color(p.muted),
        );
        let wizard = s.wizard_definition().unwrap_or_else(|| provider.wizard());
        for argument in &wizard.arguments {
            let arg_label = i18n::wizard_argument_label(lang, argument.id);
            let mut label_row = row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(spacing::S2)
                .child(field_label(p, &arg_label));
            if argument.id == ARG_INSTANCE_NAME {
                label_row = label_row.child(action_button(
                    p,
                    "wizard-name-randomize",
                    i18n::tr(lang, Key::WizardNameRandomize),
                    Some(Icon::Sparkle),
                    ButtonKind::Ghost,
                    ButtonSize::Small,
                    |s: &mut LessState, _tx: &mut Tx| s.randomize_wizard_name(),
                ));
            }
            let mut field = col().w_full().gap(spacing::S1_5).child(label_row);
            if let Some(help) = i18n::wizard_argument_help(lang, argument.id) {
                field = field.child(caption_label(p, help));
            }
            match &argument.kind {
                WizardArgumentKind::Text => {
                    let placeholder = i18n::wizard_argument_placeholder(lang, argument.id);
                    let arg_id = argument.id.to_string();
                    let edit = s
                        .wizard_values
                        .get(argument.id)
                        .cloned()
                        .unwrap_or_default();
                    let input = text_field(
                        p,
                        &edit,
                        format!("wizard-arg-{}", argument.id),
                        arg_label,
                        &placeholder,
                        text_style::INPUT,
                        move |s: &mut LessState| {
                            s.wizard_values
                                .get_mut(&arg_id)
                                .expect("wizard argument initialized")
                        },
                    )
                    .autofocus()
                    .select_all_on_focus(true)
                    .on_submit(|s: &mut LessState, tx: &mut Tx| s.submit_create_instance(tx));
                    field = field.child(input);
                }
                WizardArgumentKind::Select { options } => {
                    let current = s
                        .wizard_values
                        .get(argument.id)
                        .map(|edit| edit.text.trim().to_string())
                        .unwrap_or_default();
                    let select_options: Vec<SelectOption> = options
                        .iter()
                        .map(|option| SelectOption::new(option.value.clone(), option.label.clone()))
                        .collect();
                    let open = s.wizard_select_open.as_deref() == Some(argument.id);
                    let prefix = format!("wizard-arg-{}", argument.id);
                    let trigger_key = format!("{prefix}-trigger");
                    let spec = SelectSpec::new(
                        prefix,
                        trigger_key,
                        arg_label,
                        i18n::tr(lang, Key::FieldMcVersion),
                        select_options,
                        (!current.is_empty()).then_some(current),
                        open,
                    )
                    .with_menu_width(DIALOG_INNER_WIDTH);
                    let toggle_id = argument.id.to_string();
                    let trigger =
                        select_trigger(p, &spec, move |s: &mut LessState, tx: &mut Tx| {
                            s.wizard_select_open =
                                if s.wizard_select_open.as_deref() == Some(toggle_id.as_str()) {
                                    None
                                } else {
                                    Some(toggle_id.clone())
                                };
                            s.arm_timers(tx);
                        });
                    field = field.child(trigger);

                    if open {
                        let option_id = argument.id.to_string();
                        wizard_overlays.extend(select_overlays(
                            p,
                            &spec,
                            |s: &mut LessState, tx: &mut Tx| {
                                s.wizard_select_open = None;
                                s.arm_timers(tx);
                            },
                            move |s: &mut LessState, value: &str, tx: &mut Tx| {
                                s.set_wizard_value(&option_id, value);
                                s.wizard_select_open = None;
                                s.arm_timers(tx);
                            },
                        ));
                    }
                }
            }
            body = body.child(field);
        }
    }

    if s.wizard_manifest_job.is_some() {
        body = body.child(
            row()
                .key("wizard-manifest-status")
                .w_full()
                .center_y()
                .gap(spacing::S2)
                .child(dot(p.amber, 6.0))
                .child(
                    text(i18n::tr(lang, Key::WizardManifestLoading))
                        .font(text_style::SM)
                        .color(p.amber),
                ),
        );
    } else if s.wizard_manifest_error.is_some() {
        body = body.child(
            text(i18n::tr(lang, Key::WizardManifestOffline))
                .key("wizard-manifest-status")
                .w_full()
                .wrap()
                .font(text_style::SM.lh(18.0))
                .color(p.amber),
        );
    }

    body = body
        .child(
            text(i18n::tr(lang, Key::WizardProviderNote))
                .w_full()
                .wrap()
                .font(text_style::SM.lh(18.0))
                .color(p.faint),
        )
        .child(
            text(i18n::tr(lang, Key::CreateInstanceNote))
                .w_full()
                .wrap()
                .font(text_style::SM.lh(18.0))
                .color(p.faint),
        );

    finish_dialog(
        p,
        lang,
        body,
        s.dialog_error.as_ref(),
        "dialog-create",
        i18n::tr(lang, Key::CreateInstanceSubmit),
        |s: &mut LessState, tx: &mut Tx| s.submit_create_instance(tx),
    )
}

fn add_account_dialog(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let username_input = text_field(
        p,
        &s.draft_username,
        "draft-username",
        i18n::tr(lang, Key::FieldUsername),
        i18n::tr(lang, Key::PlaceholderUsername),
        text_style::INPUT,
        |s: &mut LessState| &mut s.draft_username,
    )
    .autofocus()
    .on_submit(|s: &mut LessState, tx: &mut Tx| s.submit_add_account(tx));

    let note = match s.draft_account_kind {
        AccountKind::Offline => i18n::tr(lang, Key::AddAccountNoteOffline),
        AccountKind::Microsoft => i18n::tr(lang, Key::AddAccountNoteMicrosoft),
    };
    let (kind_color, kind_text) = match s.draft_account_kind {
        AccountKind::Microsoft => (
            p.accent_bright,
            i18n::account_kind_label(lang, AccountKind::Microsoft),
        ),
        AccountKind::Offline => (
            p.amber,
            i18n::account_kind_label(lang, AccountKind::Offline),
        ),
    };

    let body = dialog_shell(
        p,
        "dialog-add-account",
        i18n::tr(lang, Key::AddAccountTitle),
        i18n::tr(lang, Key::AddAccountSubtitle),
        lang,
    )
    .child(form_field(
        p,
        i18n::tr(lang, Key::FieldUsername),
        None,
        None,
        username_input,
    ))
    .child(
        col()
            .w_full()
            .gap(spacing::S1_5)
            .child(caption_label(p, i18n::tr(lang, Key::FieldAccountKind)))
            .child(
                row()
                    .center_y()
                    .gap(spacing::S2_5)
                    .child(action_button(
                        p,
                        "draft-account-kind",
                        i18n::account_kind_label(lang, s.draft_account_kind),
                        None,
                        ButtonKind::Secondary,
                        ButtonSize::Regular,
                        |s: &mut LessState, _tx: &mut Tx| s.cycle_draft_account_kind(),
                    ))
                    .child(
                        row()
                            .center_y()
                            .gap(spacing::S1_5)
                            .child(dot(kind_color, 6.0))
                            .child(
                                text(i18n::tf(
                                    lang,
                                    Key::AccountKindSwitchHint,
                                    &[("kind", kind_text)],
                                ))
                                .font(text_style::CAPTION)
                                .color(p.faint),
                            ),
                    ),
            )
            .child(
                text(note)
                    .w_full()
                    .wrap()
                    .font(text_style::SM.lh(18.0))
                    .color(p.muted),
            ),
    );

    finish_dialog(
        p,
        lang,
        body,
        s.dialog_error.as_ref(),
        "dialog-add-account-submit",
        i18n::tr(lang, Key::AccountsAdd),
        |s: &mut LessState, tx: &mut Tx| s.submit_add_account(tx),
    )
}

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

fn jre_download_table(s: &LessState, p: &Palette) -> El {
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

pub fn toasts(s: &LessState, p: &Palette) -> El {
    let mut layer = col()
        .key("toast-layer")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .justify_end()
        .items_end()
        .pt(spacing::S6)
        .pb(spacing::S24)
        .px(spacing::S6)
        .gap(spacing::S2)
        .inert()
        .a11y_hidden();
    for toast in &s.toasts {
        let color = match toast.kind {
            ToastKind::Info => p.cyan,
            ToastKind::Success => p.accent_bright,
            ToastKind::Warning => p.amber,
        };
        layer = layer.child(
            row()
                .key(format!("toast-{}", toast.id))
                .px(spacing::S3_5)
                .py(spacing::S2_5)
                .center_y()
                .gap(spacing::S2)
                .radius(radius::XL)
                .fill(p.card)
                .border(control::BORDER, p.line)
                .shadow(
                    elevation::SHADOW_MD_Y,
                    elevation::SHADOW_MD_BLUR,
                    Color::BLACK.alpha(elevation::TOAST_ALPHA),
                )
                .child(dot(color, 6.0))
                .child(
                    text(toast.message.clone())
                        .font(text_style::SM_MED)
                        .color(p.text_strong),
                ),
        );
    }
    layer
}
