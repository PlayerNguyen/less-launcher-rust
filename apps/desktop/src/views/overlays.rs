//! Overlays: instance picker popup, modal dialogs and toast stack.

use less_core::AccountKind;
use less_i18n::{self as i18n, Key, Lang};
use less_instance::{
    ARG_INSTANCE_NAME, WizardArgumentKind, available_providers, find_provider,
};
use less_ui::text_style;
use less_ui::{ButtonKind, ButtonSize, Icon, Palette, dot, icon};
use rune::{
    Align, Color, El, ScrollSpec, Side, TextStyle, Tx, col, el, row, text, text_input,
};

use crate::state::{Dialog, LessState, ToastKind};
use crate::views::text_field;
use crate::widgets::{action_button, active_badge, divider, instance_summary};

pub fn instance_menu(s: &LessState, p: &Palette) -> Vec<El> {
    let lang = s.lang;
    let scrim = el()
        .key("menu-scrim")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .on_press(|s: &mut LessState, tx: &mut Tx| {
            s.instance_menu_open = false;
            s.arm_timers(tx);
        });

    let mut menu = col()
        .key("instance-menu")
        .role("menu")
        .label(i18n::tr(lang, Key::LaunchSelectInstance))
        .w(340.0)
        .padding(6.0)
        .gap(1.0)
        .radius(14.0)
        .fill(p.card)
        .border(1.0, p.line)
        .shadow(14.0, 36.0, Color::BLACK.alpha(0.5))
        .anchored("instance-trigger", Side::Top, Align::Start, 8.0)
        .on_escape(|s: &mut LessState, tx: &mut Tx| {
            s.instance_menu_open = false;
            s.arm_timers(tx);
        })
        .child(
            text(i18n::tr(lang, Key::LaunchSelectInstance))
                .font(text_style::CAPTION)
                .color(p.faint)
                .px(10.0)
                .pt(8.0)
                .pb(5.0),
        );

    if s.instances.is_empty() {
        menu = menu.child(
            row()
                .key("menu-empty")
                .w_full()
                .padding(10.0)
                .child(text(i18n::tr(lang, Key::QuickEmpty)).font(text_style::SMALL).color(p.muted)),
        );
    }

    for inst in &s.instances {
        let selected = inst.id == s.selected_instance;
        let id = inst.id.clone();
        let hue = p.loader_color(inst.loader);
        menu = menu.child(
            row()
                .key(format!("menu-instance-{}", inst.id))
                .role("button")
                .label(i18n::tf(lang, Key::SelectInstanceLabel, &[("name", &inst.name)]))
                .focusable(true)
                .w_full()
                .padding(9.0)
                .center_y()
                .justify_between()
                .gap(10.0)
                .radius(9.0)
                .fill(if selected { p.raised } else { Color::TRANSPARENT })
                .hover(p.card_hover)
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
    vec![scrim, menu]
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

fn backdrop(dialog: El) -> El {
    el()
        .key("dialog-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .fill(Color::BLACK.alpha(0.55))
        .child(dialog)
}

const DIALOG_WIDTH: f32 = 440.0;
const DIALOG_PADDING: f32 = 24.0;
const DIALOG_INNER_WIDTH: f32 = DIALOG_WIDTH - DIALOG_PADDING * 2.0;

fn modal_panel(p: &Palette, key: &'static str, width: f32, padding: f32, gap: f32) -> El {
    col()
        .key(key)
        .role("dialog")
        .w(width)
        .padding(padding)
        .gap(gap)
        .radius(16.0)
        .fill(p.card)
        .border(1.0, p.line)
        .shadow(18.0, 48.0, Color::BLACK.alpha(0.55))
}

fn dialog_shell(p: &Palette, key: &'static str, title: &str, subtitle: &str, lang: Lang) -> El {
    modal_panel(p, key, DIALOG_WIDTH, DIALOG_PADDING, 18.0)
        .label(title)
        .modal(true, |s: &mut LessState| s.close_dialog())
        .child(
            row()
                .w_full()
                .items_start()
                .justify_between()
                .gap(12.0)
                .child(
                    col()
                        .gap(4.0)
                        .child(text(title).font(TextStyle::new(18.0, 600.0).tracking(-0.3)).color(p.text_strong))
                        .child(text(subtitle).font(text_style::SMALL.lh(18.0)).color(p.muted)),
                )
                .child(
                    el()
                        .key("dialog-close")
                        .role("button")
                        .label(i18n::tr(lang, Key::DialogClose))
                        .focusable(true)
                        .size(28.0, 28.0)
                        .center()
                        .radius(7.0)
                        .hover(p.raised)
                        .on_press(|s: &mut LessState, _tx: &mut Tx| s.close_dialog())
                        .child(icon(Icon::X, 15.0, p.muted)),
                ),
        )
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
        .gap(8.0)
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
    text(label).font(text_style::SMALL_MED).color(p.text)
}

fn caption_label(p: &Palette, label: &str) -> El {
    text(label).font(text_style::CAPTION).color(p.muted)
}

fn create_instance_dialog(
    s: &LessState,
    p: &Palette,
    select_overlays: &mut Vec<El>,
) -> El {
    let lang = s.lang;
    let providers = available_providers();
    let selected_provider = find_provider(&s.wizard_provider)
        .or_else(|| providers.first().copied());

    let mut provider_buttons = row().w_full().gap(8.0);
    for provider in providers {
        let provider_id = provider.id().to_string();
        let selected = selected_provider
            .is_some_and(|selected| selected.id() == provider.id());
        provider_buttons = provider_buttons.child(
            action_button(
                p,
                format!("wizard-provider-{}", provider.id()),
                i18n::provider_label(lang, provider.id(), provider.label()),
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
            .gap(6.0)
            .child(field_label(p, i18n::tr(lang, Key::FieldInstanceProvider)))
            .child(provider_buttons),
    );

    if let Some(provider) = selected_provider {
        let provider_desc = i18n::provider_description(lang, provider.id(), provider.description());
        body = body.child(
            text(provider_desc)
                .w_full()
                .wrap()
                .font(text_style::SMALL.lh(18.0))
                .color(p.muted),
        );
        let wizard = s
            .wizard_definition()
            .unwrap_or_else(|| provider.wizard());
        for argument in &wizard.arguments {
            let arg_label = i18n::wizard_argument_label(lang, argument.id, argument.label);
            let mut label_row = row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(8.0)
                .child(field_label(p, arg_label));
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
            let mut field = col().w_full().gap(6.0).child(label_row);
            if let Some(help) =
                i18n::wizard_argument_help(lang, argument.id, argument.help)
            {
                field = field.child(caption_label(p, help));
            }
            match &argument.kind {
                WizardArgumentKind::Text { placeholder } => {
                    let placeholder = i18n::wizard_argument_placeholder(
                        lang,
                        argument.id,
                        placeholder,
                    );
                    let arg_id = argument.id.to_string();
                    let edit = s
                        .wizard_values
                        .get(argument.id)
                        .cloned()
                        .unwrap_or_default();
                    let input = text_input(&edit, TextStyle::new(13.0, 400.0))
                        .key(format!("wizard-arg-{}", argument.id))
                        .label(arg_label)
                        .placeholder(&placeholder, p.faint)
                        .color(p.text)
                        .w_full()
                        .h(38.0)
                        .px(11.0)
                        .radius(9.0)
                        .fill(p.field)
                        .border(1.0, p.line)
                        .focus_border(p.accent_bright)
                        .align_y(Align::Center)
                        .autofocus()
                        .select_all_on_focus(true)
                        .on_edit(move |s: &mut LessState| {
                            s.wizard_values
                                .get_mut(&arg_id)
                                .expect("wizard argument initialized")
                        })
                        .on_submit(|s: &mut LessState, tx: &mut Tx| {
                            s.submit_create_instance(tx)
                        });
                    field = field.child(input);
                }
                WizardArgumentKind::Select { options } => {
                    let current = s
                        .wizard_values
                        .get(argument.id)
                        .map(|edit| edit.text.trim().to_string())
                        .unwrap_or_default();
                    let current_label = options
                        .iter()
                        .find(|option| option.value == current)
                        .map(|option| option.label.clone())
                        .unwrap_or_else(|| current.clone());
                    let open = s.wizard_select_open.as_deref() == Some(argument.id);
                    let trigger_key = format!("wizard-arg-{}-trigger", argument.id);
                    let toggle_id = argument.id.to_string();
                    let trigger = row()
                        .key(trigger_key.clone())
                        .role("button")
                        .label(arg_label)
                        .focusable(true)
                        .w_full()
                        .h(38.0)
                        .px(11.0)
                        .center_y()
                        .justify_between()
                        .gap(8.0)
                        .radius(9.0)
                        .fill(p.field)
                        .border(1.0, if open { p.accent_bright } else { p.line })
                        .hover(p.raised)
                        .press(p.raised_2)
                        .motion(rune::tok::motion::SNAPPY)
                        .on_press(move |s: &mut LessState, tx: &mut Tx| {
                            s.wizard_select_open =
                                if s.wizard_select_open.as_deref() == Some(toggle_id.as_str()) {
                                    None
                                } else {
                                    Some(toggle_id.clone())
                                };
                            s.arm_timers(tx);
                        })
                        .child(
                            text(if current_label.is_empty() {
                                i18n::tr(lang, Key::FieldMcVersion).to_string()
                            } else {
                                current_label
                            })
                            .font(TextStyle::new(13.0, 400.0))
                            .color(if current.is_empty() { p.faint } else { p.text })
                            .grow(1.0)
                            .min_w(0.0)
                            .truncate(),
                        )
                        .child(icon(Icon::ChevronDown, 14.0, p.faint));
                    field = field.child(trigger);

                    if open && !options.is_empty() {
                        select_overlays.push(
                            el()
                                .key("wizard-select-scrim")
                                .absolute(0.0, 0.0)
                                .w_full()
                                .h_full()
                                .on_press(|s: &mut LessState, tx: &mut Tx| {
                                    s.wizard_select_open = None;
                                    s.arm_timers(tx);
                                }),
                        );
                        let mut menu = col()
                            .key(format!("wizard-arg-{}-menu", argument.id))
                            .role("listbox")
                            .label(arg_label)
                            .w(DIALOG_INNER_WIDTH)
                            .max_h(226.0)
                            .min_h(0.0)
                            .padding(4.0)
                            .gap(1.0)
                            .radius(12.0)
                            .fill(p.card)
                            .border(1.0, p.line)
                            .shadow(12.0, 32.0, Color::BLACK.alpha(0.45))
                            .anchored(trigger_key, Side::Bottom, Align::Start, 6.0)
                            .scroll(ScrollSpec::default())
                            .on_escape(|s: &mut LessState, tx: &mut Tx| {
                                s.wizard_select_open = None;
                                s.arm_timers(tx);
                            });
                        for option in options {
                            let option_id = argument.id.to_string();
                            let value = option.value.clone();
                            let selected = option.value == current;
                            menu = menu.child(
                                row()
                                    .key(format!(
                                        "wizard-arg-{}-option-{}",
                                        argument.id, option.value
                                    ))
                                    .role("button")
                                    .label(option.label.clone())
                                    .focusable(true)
                                    .w_full()
                                    .h(32.0)
                                    .px(10.0)
                                    .center_y()
                                    .justify_between()
                                    .gap(8.0)
                                    .radius(7.0)
                                    .fill(if selected {
                                        p.raised
                                    } else {
                                        Color::TRANSPARENT
                                    })
                                    .hover(p.card_hover)
                                    .press(p.raised_2)
                                    .on_press(move |s: &mut LessState, tx: &mut Tx| {
                                        s.set_wizard_value(&option_id, &value);
                                        s.wizard_select_open = None;
                                        s.arm_timers(tx);
                                    })
                                    .child(
                                        text(option.label.clone())
                                            .font(text_style::SMALL_MED)
                                            .color(if selected { p.accent_bright } else { p.text })
                                            .grow(1.0)
                                            .min_w(0.0)
                                            .truncate(),
                                    )
                                    .children(selected.then(|| {
                                        icon(Icon::Check, 14.0, p.accent_bright)
                                    })),
                            );
                        }
                        select_overlays.push(menu);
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
                .gap(8.0)
                .child(dot(p.amber, 6.0))
                .child(
                    text(i18n::tr(lang, Key::WizardManifestLoading))
                        .font(text_style::SMALL)
                        .color(p.amber),
                ),
        );
    } else if s.wizard_manifest_error.is_some() {
        body = body.child(
            text(i18n::tr(lang, Key::WizardManifestOffline))
                .key("wizard-manifest-status")
                .w_full()
                .wrap()
                .font(text_style::SMALL.lh(18.0))
                .color(p.amber),
        );
    }

    body = body
        .child(
            text(i18n::tr(lang, Key::WizardProviderNote))
                .w_full()
                .wrap()
                .font(text_style::SMALL.lh(18.0))
                .color(p.faint),
        )
        .child(
            text(i18n::tr(lang, Key::CreateInstanceNote))
                .w_full()
                .wrap()
                .font(text_style::SMALL.lh(18.0))
                .color(p.faint),
        );

    if let Some(error) = &s.dialog_error {
        body = body.child(text(error.clone()).font(text_style::SMALL_MED).color(p.red_soft));
    }

    body = body.child(dialog_footer(
        p,
        lang,
        "dialog-create",
        i18n::tr(lang, Key::CreateInstanceSubmit),
        |s: &mut LessState, tx: &mut Tx| s.submit_create_instance(tx),
    ));
    backdrop(body)
}

fn add_account_dialog(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let username_input = text_field(
        p,
        &s.draft_username,
        "draft-username",
        i18n::tr(lang, Key::FieldUsername),
        i18n::tr(lang, Key::PlaceholderUsername),
        TextStyle::new(13.0, 400.0),
        |s: &mut LessState| &mut s.draft_username,
    )
    .w_full()
    .autofocus()
    .on_submit(|s: &mut LessState, tx: &mut Tx| s.submit_add_account(tx));

    let note = match s.draft_account_kind {
        AccountKind::Offline => i18n::tr(lang, Key::AddAccountNoteOffline),
        AccountKind::Microsoft => i18n::tr(lang, Key::AddAccountNoteMicrosoft),
    };
    let (kind_color, kind_text) = match s.draft_account_kind {
        AccountKind::Microsoft => (p.accent_bright, i18n::account_kind_label(lang, AccountKind::Microsoft)),
        AccountKind::Offline => (p.amber, i18n::account_kind_label(lang, AccountKind::Offline)),
    };

    let mut body = dialog_shell(
        p,
        "dialog-add-account",
        i18n::tr(lang, Key::AddAccountTitle),
        i18n::tr(lang, Key::AddAccountSubtitle),
        lang,
    )
    .child(col().w_full().gap(6.0).child(field_label(p, i18n::tr(lang, Key::FieldUsername))).child(username_input))
    .child(
        col()
            .w_full()
            .gap(6.0)
            .child(caption_label(p, i18n::tr(lang, Key::FieldAccountKind)))
            .child(
                row()
                    .center_y()
                    .gap(10.0)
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
                            .gap(6.0)
                            .child(dot(kind_color, 6.0))
                            .child(
                                text(i18n::tf(lang, Key::AccountKindSwitchHint, &[("kind", kind_text)]))
                                    .font(text_style::CAPTION)
                                    .color(p.faint),
                            ),
                    ),
            )
            .child(text(note).w_full().wrap().font(text_style::SMALL.lh(18.0)).color(p.muted)),
    );

    if let Some(error) = &s.dialog_error {
        body = body.child(text(error.clone()).font(text_style::SMALL_MED).color(p.red_soft));
    }

    body = body.child(dialog_footer(
        p,
        lang,
        "dialog-add-account-submit",
        i18n::tr(lang, Key::AccountsAdd),
        |s: &mut LessState, tx: &mut Tx| s.submit_add_account(tx),
    ));
    backdrop(body)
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
        .gap(12.0)
        .child(
            row()
                .center_y()
                .gap(12.0)
                .grow(1.0)
                .min_w(0.0)
                .child(
                    el()
                        .size(38.0, 38.0)
                        .radius(10.0)
                        .center()
                        .fill(p.raised)
                        .border(1.0, p.line_soft)
                        .shrink()
                        .child(icon(Icon::Cpu, 18.0, p.accent_bright)),
                )
                .child(
                    col()
                        .gap(2.0)
                        .grow(1.0)
                        .min_w(0.0)
                        .child(
                            text(title.clone())
                                .font(TextStyle::new(18.0, 600.0).tracking(-0.3))
                                .color(p.text_strong)
                                .truncate(),
                        )
                        .child(
                            row()
                                .center_y()
                                .gap(6.0)
                                .child(dot(if installed { p.accent_bright } else { p.amber }, 6.0))
                                .child(text(subtitle).font(text_style::SMALL).color(p.muted)),
                        ),
                ),
        )
        .child(
            el()
                .key("java-profile-dialog-close")
                .role("button")
                .label(i18n::tr(lang, Key::DialogClose))
                .focusable(true)
                .size(30.0, 30.0)
                .center()
                .radius(8.0)
                .hover(p.raised)
                .on_press(|s: &mut LessState, _tx: &mut Tx| s.close_java_profile_dialog())
                .child(icon(Icon::X, 15.0, p.muted)),
        );

    let name_input = text_field(
        p,
        &s.java_name,
        "java-profile-name",
        i18n::tr(lang, Key::SettingsJavaProfileName),
        "Java 21",
        TextStyle::new(13.0, 500.0),
        |s: &mut LessState| &mut s.java_name,
    );

    let mut shell = modal_panel(p, "java-profile-dialog", 540.0, 22.0, 16.0)
        .label(title.clone())
        .modal(true, |s: &mut LessState| s.close_java_profile_dialog())
        .child(header)
        .child(divider(p))
        .child(
            col()
                .w_full()
                .gap(6.0)
                .child(field_label(p, i18n::tr(lang, Key::SettingsJavaProfileName)))
                .child(name_input),
        );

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
            .h(38.0)
            .px(11.0)
            .grow(1.0)
            .min_w(0.0)
            .center_y()
            .radius(9.0)
            .fill(p.field)
            .border(1.0, p.line)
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
        let browse_button = el()
            .key("java-path-browse")
            .role("button")
            .label(i18n::tr(lang, Key::SettingsJavaProfileBrowse))
            .focusable(true)
            .size(38.0, 38.0)
            .center()
            .radius(9.0)
            .fill(p.field)
            .border(1.0, p.line)
            .hover(p.raised)
            .on_press(|s: &mut LessState, tx: &mut Tx| {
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
            })
            .child(icon(Icon::FolderOpen, 16.0, p.muted));
        let jvm_input = text_input(&s.jvm_args, TextStyle::new(12.0, 400.0).mono())
            .key("jvm-args")
            .label(i18n::tr(lang, Key::SettingsJvmArgs))
            .placeholder("-XX:+UseG1GC ...", p.faint)
            .color(p.text)
            .w_full()
            .h(96.0)
            .px(11.0)
            .py(9.0)
            .radius(9.0)
            .fill(p.field)
            .border(1.0, p.line)
            .focus_border(p.accent_bright)
            .on_edit(|s: &mut LessState| &mut s.jvm_args);

        shell = shell
            .child(divider(p))
            .child(
                col()
                    .w_full()
                    .gap(8.0)
                    .child(
                        row()
                            .w_full()
                            .center_y()
                            .justify_between()
                            .gap(8.0)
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
                            .gap(8.0)
                            .child(path_display)
                            .child(browse_button),
                    ),
            )
            .child(divider(p))
            .child(
                col()
                    .w_full()
                    .gap(8.0)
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
                    .gap(8.0)
                    .child(
                        row()
                            .center_y()
                            .gap(8.0)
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
                            .gap(8.0)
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
            .gap(8.0);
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
                    .gap(6.0)
                    .child(field_label(p, i18n::tr(lang, Key::SettingsJavaProfileMajor)))
                    .child(major_row),
            )
            .child(
                col()
                    .w_full()
                    .gap(10.0)
                    .child(
                        row()
                            .w_full()
                            .center_y()
                            .justify_between()
                            .gap(8.0)
                            .child(
                                text(i18n::tr(lang, Key::SettingsJreHint))
                                    .grow(1.0)
                                    .min_w(0.0)
                                    .wrap()
                                    .font(text_style::SMALL.lh(18.0))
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
                    .gap(8.0)
                    .child(dot(p.amber, 6.0))
                    .child(
                        text(i18n::tf(
                            lang,
                            Key::SettingsJreDownloading,
                            &[("major", &major)],
                        ))
                        .font(text_style::SMALL)
                        .color(p.amber),
                    ),
            );
        }
        let downloaded = less_jre::scan_java_roots(&[s.jre_install_root()]);
        if !downloaded.is_empty() {
            let mut list = col().key("java-available-runtimes").w_full().gap(6.0);
            for (i, installation) in downloaded.into_iter().enumerate() {
                let executable = installation.executable.to_string_lossy().into_owned();
                let label = installation
                    .major
                    .map(|major| format!("Java {major}"))
                    .unwrap_or_else(|| "Java".to_string());
                let path_for_press = std::path::PathBuf::from(executable.clone());
                list = list.child(
                    row()
                        .key(format!("java-available-{i}"))
                        .w_full()
                        .center_y()
                        .gap(10.0)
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
                    .gap(6.0)
                    .child(
                        text(i18n::tr(lang, Key::SettingsJavaAvailableTitle))
                            .font(text_style::CAPTION)
                            .color(p.faint),
                    )
                    .child(list),
            );
        }
        shell = shell
            .child(divider(p))
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .center_y()
                    .gap(8.0)
                    .child(delete_button)
                    .child(cancel_button()),
            );
    }
    backdrop(shell)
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
        .gap(6.0)
        .child(
            row()
                .w_full()
                .center_y()
                .gap(10.0)
                .px(2.0)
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
                .child(el().w(96.0)),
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
                .gap(10.0)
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
        .pt(24.0)
        .pb(104.0)
        .px(24.0)
        .gap(8.0)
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
                .px(14.0)
                .py(10.0)
                .center_y()
                .gap(9.0)
                .radius(10.0)
                .fill(p.card)
                .border(1.0, p.line)
                .shadow(8.0, 24.0, Color::BLACK.alpha(0.45))
                .child(dot(color, 6.0))
                .child(text(toast.message.clone()).font(text_style::SMALL_MED).color(p.text_strong)),
        );
    }
    layer
}
