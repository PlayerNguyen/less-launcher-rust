//! Settings view: grouped, quiet preference cards.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{
    ButtonKind, ButtonSize, Icon, Palette, SelectOption, SelectSpec, action_button, card, control,
    divider, icon, radius, select_overlays, select_trigger, slider, spacing, switch,
};
use rune::{Color, El, Tx, col, el, row, text};

use super::active_badge::active_badge;
use crate::state::LessState;
use less_ui::section_header;

pub fn view(s: &LessState, p: &Palette, overlays: &mut Vec<El>) -> El {
    let lang = s.lang;
    let ram_value = s.selected_instance().map(|instance| instance.ram_gb);

    let auto_switch = switch(
        p,
        s.auto_console,
        i18n::tr(lang, Key::SettingsAutoConsole),
        |s: &mut LessState, tx: &mut Tx| s.toggle_auto_console(tx),
    );
    let verify_switch = switch(
        p,
        s.verify_every_launch,
        i18n::tr(lang, Key::SettingsVerifyEveryLaunch),
        |s: &mut LessState, tx: &mut Tx| s.toggle_verify_every_launch(tx),
    )
    .key("verify-every-launch-switch");

    // --- Performance ---
    let ram_card = if let Some(ram_value) = ram_value {
        let ram_slider = slider(
            p,
            "ram-slider",
            ram_value as f32,
            less_core::MIN_RAM_GB as f32..=less_core::MAX_RAM_GB as f32,
            1.0,
            i18n::tr(lang, Key::SettingsRamTitle),
            format!("{ram_value} GB"),
            |s: &mut LessState, v, _| s.set_ram(v),
        );
        card(p).key("settings-ram").w_full().child(
            col()
                .w_full()
                .px(spacing::S4)
                .pt(spacing::S4)
                .pb(spacing::S3_5)
                .gap(spacing::S3)
                .child(
                    row()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .gap(spacing::S3)
                        .child(
                            col()
                                .gap(spacing::S1)
                                .child(
                                    text(i18n::tr(lang, Key::SettingsRamTitle))
                                        .font(text_style::BASE_SEMIBOLD)
                                        .color(p.text_strong),
                                )
                                .child(
                                    text(i18n::tr(lang, Key::SettingsRamHint))
                                        .font(text_style::SM)
                                        .color(p.muted),
                                ),
                        )
                        .child(
                            row()
                                .center_y()
                                .gap(spacing::S1)
                                .child(
                                    text(format!("{ram_value}"))
                                        .font(text_style::NUMERIC)
                                        .color(p.text_strong),
                                )
                                .child(text("GB").font(text_style::SM_MED).color(p.muted)),
                        ),
                )
                .child(ram_slider)
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .child(
                            text(format!("{} GB", less_core::MIN_RAM_GB))
                                .font(text_style::CAPTION)
                                .color(p.faint),
                        )
                        .child(
                            text(i18n::tf(
                                lang,
                                Key::SettingsRamRecommended,
                                &[("gb", &less_core::DEFAULT_RAM_GB.to_string())],
                            ))
                            .font(text_style::CAPTION)
                            .color(p.faint),
                        )
                        .child(
                            text(format!("{} GB", less_core::MAX_RAM_GB))
                                .font(text_style::CAPTION)
                                .color(p.faint),
                        ),
                ),
        )
    } else {
        card(p).key("settings-ram").w_full().child(
            col()
                .w_full()
                .px(spacing::S4)
                .py(spacing::S4)
                .gap(spacing::S1)
                .child(
                    text(i18n::tr(lang, Key::SettingsRamTitle))
                        .font(text_style::BASE_SEMIBOLD)
                        .color(p.text_strong),
                )
                .child(
                    text(i18n::tr(lang, Key::SettingsNoInstance))
                        .font(text_style::SM)
                        .color(p.muted),
                ),
        )
    };

    // --- Java profiles ---
    let mut java_list = col().key("java-profile-list").w_full().gap(spacing::S0_5);
    if s.java_profiles.is_empty() {
        java_list = java_list.child(
            text(i18n::tr(lang, Key::SettingsJavaProfilesEmpty))
                .font(text_style::SM)
                .color(p.muted)
                .py(spacing::S2),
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
                .padding(spacing::S3)
                .center_y()
                .justify_between()
                .gap(spacing::S3)
                .fill(if active {
                    p.card_hover
                } else {
                    Color::TRANSPARENT
                })
                .hover(p.card_hover)
                .on_press(move |s: &mut LessState, _tx: &mut Tx| {
                    s.open_java_profile_dialog(idx);
                })
                .child(
                    row()
                        .center_y()
                        .gap(spacing::S3)
                        .grow(1.0)
                        .min_w(0.0)
                        .child(
                            el().size(control::ICON_TILE, control::ICON_TILE)
                                .radius(radius::LG)
                                .center()
                                .fill(p.raised)
                                .border(control::BORDER, p.line_soft)
                                .shrink()
                                .child(icon(Icon::Cpu, 16.0, p.accent_bright)),
                        )
                        .child(
                            col()
                                .grow(1.0)
                                .min_w(0.0)
                                .gap(spacing::S0_5)
                                .child(
                                    row()
                                        .center_y()
                                        .gap(spacing::S2)
                                        .child(
                                            text(profile.name.clone())
                                                .font(text_style::BASE_SEMIBOLD)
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
                                        .font(text_style::SM)
                                        .color(if installed { p.muted } else { p.amber })
                                        .truncate(),
                                ),
                        ),
                )
                .child(
                    row()
                        .center_y()
                        .gap(spacing::S2)
                        .children(active.then(|| {
                            active_badge(p, i18n::tr(lang, Key::SettingsJavaProfileActive))
                        }))
                        .child(icon(Icon::ChevronRight, 14.0, p.dim)),
                ),
        );
    }
    let java_card = card(p).key("settings-java").w_full().child(
        col()
            .w_full()
            .px(spacing::S4)
            .py(spacing::S4)
            .gap(spacing::S3)
            .child(
                row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(spacing::S3)
                    .child(
                        col()
                            .gap(spacing::S1)
                            .grow(1.0)
                            .min_w(0.0)
                            .child(
                                text(i18n::tr(lang, Key::SettingsJavaProfilesTitle))
                                    .font(text_style::BASE_SEMIBOLD)
                                    .color(p.text_strong),
                            )
                            .child(
                                text(i18n::tr(lang, Key::SettingsJavaProfilesHint))
                                    .font(text_style::SM)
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
    let display_card = card(p).key("settings-resolution").w_full().child(
        col()
            .w_full()
            .px(spacing::S4)
            .py(spacing::S4)
            .gap(spacing::S2_5)
            .child(
                col()
                    .gap(spacing::S1)
                    .child(
                        text(i18n::tr(lang, Key::SettingsWindowSize))
                            .font(text_style::BASE_SEMIBOLD)
                            .color(p.text_strong),
                    )
                    .child(
                        text(i18n::tr(lang, Key::SettingsWindowSizeHint))
                            .font(text_style::SM)
                            .color(p.muted),
                    ),
            )
            .child(
                row()
                    .gap(spacing::S3_5)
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
        .gap(spacing::S2)
        .child(launch_card)
        .child(verify_card);

    // --- Language ---
    let options: Vec<SelectOption> = Lang::ALL
        .iter()
        .map(|option| SelectOption::new(option.code(), option.label()))
        .collect();
    let language_spec = SelectSpec::new(
        "language-select",
        "language-select-trigger",
        i18n::tr(lang, Key::SettingsLanguageTitle),
        i18n::tr(lang, Key::SettingsLanguageTitle),
        options,
        Some(lang.code().to_string()),
        s.lang_select_open,
    )
    .with_trigger_width(210.0)
    .with_menu_width(210.0);
    let language_select = select_trigger(p, &language_spec, |s: &mut LessState, _tx: &mut Tx| {
        s.lang_select_open = !s.lang_select_open
    });
    overlays.extend(select_overlays(
        p,
        &language_spec,
        |s: &mut LessState, _tx: &mut Tx| s.lang_select_open = false,
        |s: &mut LessState, id: &str, tx: &mut Tx| {
            if let Some(selected) = Lang::from_code(id) {
                s.set_lang(selected, tx);
            }
            s.lang_select_open = false;
        },
    ));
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
        .max_w(control::CONTENT_MAX)
        .gap(spacing::S6)
        .child(section_header(
            p,
            i18n::tr(lang, Key::SettingsTitle),
            i18n::tr(lang, Key::SettingsSubtitle),
        ))
        .child(group(
            p,
            i18n::tr(lang, Key::SettingsGroupLanguage),
            language_card,
        ))
        .child(group(
            p,
            i18n::tr(lang, Key::SettingsGroupPerformance),
            ram_card,
        ))
        .child(group(p, i18n::tr(lang, Key::SettingsGroupJava), java_card))
        .child(group(
            p,
            i18n::tr(lang, Key::SettingsGroupDisplay),
            display_card,
        ))
        .child(group(
            p,
            i18n::tr(lang, Key::SettingsGroupLaunch),
            launch_cards,
        ))
}

fn setting_card(p: &Palette, key: &'static str, title: &str, subtitle: &str, control: El) -> El {
    card(p).key(key).w_full().child(
        row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(spacing::S4)
            .px(spacing::S4)
            .py(spacing::S4)
            .child(
                col()
                    .gap(spacing::S1)
                    .grow(1.0)
                    .min_w(0.0)
                    .child(
                        text(title.to_string())
                            .font(text_style::BASE_SEMIBOLD)
                            .color(p.text_strong),
                    )
                    .child(
                        text(subtitle.to_string())
                            .font(text_style::SM)
                            .color(p.muted),
                    ),
            )
            .child(control),
    )
}

fn group(p: &Palette, title: &str, content: El) -> El {
    col()
        .w_full()
        .gap(spacing::S2)
        .child(
            text(title)
                .font(text_style::SM_MED)
                .color(p.muted)
                .pl(spacing::S0_5),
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
        .gap(spacing::S1)
        .child(text(label).font(text_style::CAPTION).color(p.muted))
        .child(
            row()
                .center_y()
                .gap(spacing::S1_5)
                .child(
                    less_ui::text_field(
                        p,
                        edit,
                        key,
                        label,
                        placeholder,
                        text_style::mono(12.5, 500.0),
                        lens,
                    )
                    .w(148.0),
                )
                .child(text("px").font(text_style::CAPTION).color(p.faint)),
        )
}
