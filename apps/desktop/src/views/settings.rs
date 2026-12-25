//! Settings view: grouped, quiet preference cards.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{ButtonKind, ButtonSize, Icon, Palette, icon};
use rune::{Align, Color, El, TextStyle, Tx, col, el, row, text, text_input};

use crate::state::LessState;
use crate::widgets::{action_button, active_badge, divider, section_header, themed_kit};

pub fn view(s: &LessState, p: &Palette, overlays: &mut Vec<El>) -> El {
    let lang = s.lang;
    let ram_value = s.selected_instance().map(|instance| instance.ram_gb);
    let kit = themed_kit(p);

    let auto_switch = rune_kit::Switch::new(s.auto_console)
        .label(i18n::tr(lang, Key::SettingsAutoConsole))
        .hide_label()
        .on_toggle_tx(|s: &mut LessState, tx: &mut Tx| s.toggle_auto_console(tx))
        .build(&kit);
    let verify_switch = rune_kit::Switch::new(s.verify_every_launch)
        .key("verify-every-launch-switch")
        .label(i18n::tr(lang, Key::SettingsVerifyEveryLaunch))
        .hide_label()
        .on_toggle_tx(|s: &mut LessState, tx: &mut Tx| s.toggle_verify_every_launch(tx))
        .build(&kit);

    // --- Performance ---
    let ram_card = if let Some(ram_value) = ram_value {
        let ram_slider = rune_kit::Slider::new("ram-slider", ram_value as f32)
            .range(less_core::MIN_RAM_GB as f32..=less_core::MAX_RAM_GB as f32)
            .step(1.0)
            .fill()
            .label(i18n::tr(lang, Key::SettingsRamTitle))
            .hide_label()
            .value_text(format!("{ram_value} GB"))
            .on_change(|s: &mut LessState, v, _| s.set_ram(v))
            .build(&kit);
        col()
            .key("settings-ram")
            .w_full()
            .radius(14.0)
            .fill(p.card)
            .border(1.0, p.line_soft)
            .child(
                col()
                    .w_full()
                    .px(18.0)
                    .pt(16.0)
                    .pb(14.0)
                    .gap(12.0)
                    .child(
                        row()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .gap(12.0)
                            .child(
                                col()
                                    .gap(3.0)
                                    .child(
                                        text(i18n::tr(lang, Key::SettingsRamTitle))
                                            .font(text_style::BODY_SEMIBOLD)
                                            .color(p.text_strong),
                                    )
                                    .child(
                                        text(i18n::tr(lang, Key::SettingsRamHint))
                                            .font(text_style::SMALL)
                                            .color(p.muted),
                                    ),
                            )
                            .child(
                                row()
                                    .center_y()
                                    .gap(3.0)
                                    .child(
                                        text(format!("{ram_value}"))
                                            .font(TextStyle::new(26.0, 700.0).tracking(-0.6))
                                            .color(p.text_strong),
                                    )
                                    .child(text("GB").font(text_style::SMALL_MED).color(p.muted)),
                            ),
                    )
                    .child(ram_slider)
                    .child(
                        row()
                            .w_full()
                            .justify_between()
                            .child(text(format!("{} GB", less_core::MIN_RAM_GB)).font(text_style::CAPTION).color(p.faint))
                            .child(
                                text(i18n::tf(lang, Key::SettingsRamRecommended, &[("gb", &less_core::DEFAULT_RAM_GB.to_string())]))
                                    .font(text_style::CAPTION)
                                    .color(p.faint),
                            )
                            .child(text(format!("{} GB", less_core::MAX_RAM_GB)).font(text_style::CAPTION).color(p.faint)),
                    ),
            )
    } else {
        col()
            .key("settings-ram")
            .w_full()
            .radius(14.0)
            .fill(p.card)
            .border(1.0, p.line_soft)
            .child(
                col()
                    .w_full()
                    .px(18.0)
                    .py(16.0)
                    .gap(4.0)
                    .child(
                        text(i18n::tr(lang, Key::SettingsRamTitle))
                            .font(text_style::BODY_SEMIBOLD)
                            .color(p.text_strong),
                    )
                    .child(
                        text(i18n::tr(lang, Key::SettingsNoInstance))
                            .font(text_style::SMALL)
                            .color(p.muted),
                    ),
            )
    };

    // --- Java profiles ---
    let mut java_list = col().key("java-profile-list").w_full().gap(2.0);
    if s.java_profiles.is_empty() {
        java_list = java_list.child(
            text(i18n::tr(lang, Key::SettingsJavaProfilesEmpty))
                .font(text_style::SMALL)
                .color(p.muted)
                .py(8.0),
        );
    }
    for (idx, profile) in s.java_profiles.iter().enumerate() {
        let active = idx == s.active_java_profile;
        let installed = LessState::java_profile_installed(profile);
        let subtitle = match &profile.path {
            Some(path) if installed => path.clone(),
            Some(path) => format!(
                "{} · {}",
                i18n::tr(lang, Key::SettingsJavaProfileMissing),
                path
            ),
            None => i18n::tr(lang, Key::SettingsJavaProfileMissing).to_string(),
        };
        if idx > 0 {
            java_list = java_list.child(divider(p));
        }
        java_list = java_list.child(
            row()
                .key(format!("java-profile-{}", profile.id))
                .role("button")
                .label(profile.name.clone())
                .focusable(true)
                .w_full()
                .padding(13.0)
                .pl(14.0)
                .pr(14.0)
                .center_y()
                .justify_between()
                .gap(12.0)
                .fill(if active { p.card_hover } else { Color::TRANSPARENT })
                .hover(p.card_hover)
                .on_press(move |s: &mut LessState, _tx: &mut Tx| {
                    s.open_java_profile_dialog(idx);
                })
                .child(
                    row()
                        .center_y()
                        .gap(12.0)
                        .grow(1.0)
                        .min_w(0.0)
                        .child(
                            el()
                                .size(36.0, 36.0)
                                .radius(9.0)
                                .center()
                                .fill(p.raised)
                                .border(1.0, p.line_soft)
                                .shrink()
                                .child(icon(Icon::Cpu, 16.0, p.accent_bright)),
                        )
                        .child(
                            col()
                                .grow(1.0)
                                .min_w(0.0)
                                .gap(2.0)
                                .child(
                                    row()
                                        .center_y()
                                        .gap(8.0)
                                        .child(
                                            text(profile.name.clone())
                                                .font(text_style::BODY_SEMIBOLD)
                                                .color(p.text_strong)
                                                .truncate(),
                                        )
                                        .child(
                                            text(format!("Java {}", profile.major))
                                                .font(text_style::CAPTION)
                                                .color(p.faint),
                                        ),
                                )
                                .child(
                                    text(subtitle)
                                        .font(text_style::SMALL)
                                        .color(if installed { p.muted } else { p.amber })
                                        .truncate(),
                                ),
                        ),
                )
                .child(
                    row()
                        .center_y()
                        .gap(8.0)
                        .children(active.then(|| {
                            active_badge(p, i18n::tr(lang, Key::SettingsJavaProfileActive))
                        }))
                        .child(icon(Icon::ChevronRight, 14.0, p.dim)),
                ),
        );
    }
    let java_card = col()
        .key("settings-java")
        .w_full()
        .radius(14.0)
        .fill(p.card)
        .border(1.0, p.line_soft)
        .child(
            col()
                .w_full()
                .px(18.0)
                .py(16.0)
                .gap(12.0)
                .child(
                    row()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .gap(12.0)
                        .child(
                            col()
                                .gap(3.0)
                                .grow(1.0)
                                .min_w(0.0)
                                .child(
                                    text(i18n::tr(lang, Key::SettingsJavaProfilesTitle))
                                        .font(text_style::BODY_SEMIBOLD)
                                        .color(p.text_strong),
                                )
                                .child(
                                    text(i18n::tr(lang, Key::SettingsJavaProfilesHint))
                                        .font(text_style::SMALL)
                                        .color(p.muted),
                                ),
                        )
                        .child(action_button(
                            p,
                            "java-profile-add",
                            i18n::tr(lang, Key::SettingsJavaProfileAdd),
                            Some(Icon::Plus),
                            ButtonKind::Secondary,
                            ButtonSize::Regular,
                            |s: &mut LessState, tx: &mut Tx| s.add_java_profile(tx),
                        )),
                )
                .child(java_list),
        );

    // --- Display ---
    let display_card = col()
        .key("settings-resolution")
        .w_full()
        .radius(14.0)
        .fill(p.card)
        .border(1.0, p.line_soft)
        .child(
            col()
                .w_full()
                .px(18.0)
                .py(16.0)
                .gap(10.0)
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            text(i18n::tr(lang, Key::SettingsWindowSize))
                                .font(text_style::BODY_SEMIBOLD)
                                .color(p.text_strong),
                        )
                        .child(
                            text(i18n::tr(lang, Key::SettingsWindowSizeHint))
                                .font(text_style::SMALL)
                                .color(p.muted),
                        ),
                )
                .child(
                    row()
                        .gap(14.0)
                        .child(res_field(
                            p,
                            &s.res_width,
                            "res-width",
                            i18n::tr(lang, Key::SettingsWidth),
                            "1280",
                            |s: &mut LessState| &mut s.res_width,
                        ))
                        .child(res_field(
                            p,
                            &s.res_height,
                            "res-height",
                            i18n::tr(lang, Key::SettingsHeight),
                            "720",
                            |s: &mut LessState| &mut s.res_height,
                        )),
                ),
        );

    // --- Launch behaviour ---
    let launch_card = setting_card(
        p,
        "settings-console-toggle",
        i18n::tr(lang, Key::SettingsAutoConsole),
        i18n::tr(lang, Key::SettingsAutoConsoleHint),
        auto_switch,
    );
    let verify_card = setting_card(
        p,
        "settings-verify-every-launch",
        i18n::tr(lang, Key::SettingsVerifyEveryLaunch),
        i18n::tr(lang, Key::SettingsVerifyEveryLaunchHint),
        verify_switch,
    );
    let launch_cards = col()
        .w_full()
        .gap(8.0)
        .child(launch_card)
        .child(verify_card);

    // --- Language ---
    let options: Vec<rune_kit::SelectOption> = Lang::ALL
        .iter()
        .map(|option| rune_kit::SelectOption::new(option.code(), option.label()))
        .collect();
    let language_select = rune_kit::Select::options("language-select", &options)
        .label(i18n::tr(lang, Key::SettingsLanguageTitle))
        .placeholder(i18n::tr(lang, Key::SettingsLanguageTitle))
        .appearance(rune_kit::SelectAppearance::Field)
        .width(210.0)
        .current(Some(lang.code()))
        .open(s.lang_select_open)
        .on_toggle(|s: &mut LessState| s.lang_select_open = !s.lang_select_open)
        .on_close(|s: &mut LessState| s.lang_select_open = false)
        .on_choose(|s: &mut LessState, id: &str, tx: &mut Tx| {
            if let Some(selected) = Lang::from_code(id) {
                s.set_lang(selected, tx);
            }
            s.lang_select_open = false;
        })
        .build(&kit, overlays);
    let language_card = setting_card(
        p,
        "settings-language",
        i18n::tr(lang, Key::SettingsLanguageTitle),
        i18n::tr(lang, Key::SettingsLanguageHint),
        language_select,
    );

    col()
        .key("view-settings")
        .w_full()
        .max_w(800.0)
        .gap(22.0)
        .child(section_header(
            p,
            i18n::tr(lang, Key::SettingsTitle),
            i18n::tr(lang, Key::SettingsSubtitle),
        ))
        .child(group(p, i18n::tr(lang, Key::SettingsGroupLanguage), language_card))
        .child(group(p, i18n::tr(lang, Key::SettingsGroupPerformance), ram_card))
        .child(group(p, i18n::tr(lang, Key::SettingsGroupJava), java_card))
        .child(group(p, i18n::tr(lang, Key::SettingsGroupDisplay), display_card))
        .child(group(p, i18n::tr(lang, Key::SettingsGroupLaunch), launch_cards))
}

fn setting_card(
    p: &Palette,
    key: &'static str,
    title: &str,
    subtitle: &str,
    control: El,
) -> El {
    col()
        .key(key)
        .w_full()
        .radius(14.0)
        .fill(p.card)
        .border(1.0, p.line_soft)
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(16.0)
                .px(18.0)
                .py(16.0)
                .child(
                    col()
                        .gap(3.0)
                        .grow(1.0)
                        .min_w(0.0)
                        .child(
                            text(title.to_string())
                                .font(text_style::BODY_SEMIBOLD)
                                .color(p.text_strong),
                        )
                        .child(
                            text(subtitle.to_string())
                                .font(text_style::SMALL)
                                .color(p.muted),
                        ),
                )
                .child(control),
        )
}

fn group(p: &Palette, title: &str, content: El) -> El {
    col()
        .w_full()
        .gap(8.0)
        .child(
            text(title)
                .font(text_style::SMALL_MED)
                .color(p.muted)
                .pl(2.0),
        )
        .child(content)
}

fn res_field<S: 'static>(
    p: &Palette,
    edit: &rune::TextEdit,
    key: &'static str,
    label: &str,
    placeholder: &str,
    lens: for<'a> fn(&'a mut S) -> &'a mut rune::TextEdit,
) -> El {
    col()
        .gap(5.0)
        .child(text(label).font(text_style::CAPTION).color(p.muted))
        .child(
            row()
                .center_y()
                .gap(6.0)
                .child(
                    text_input(edit, TextStyle::new(12.5, 500.0).mono())
                        .key(key)
                        .label(label)
                        .placeholder(placeholder, p.faint)
                        .color(p.text)
                        .w(148.0)
                        .h(38.0)
                        .px(11.0)
                        .radius(9.0)
                        .fill(p.field)
                        .border(1.0, p.line)
                        .focus_border(p.accent_bright)
                        .align_y(Align::Center)
                        .on_edit(lens),
                )
                .child(text("px").font(text_style::CAPTION).color(p.faint)),
        )
}
