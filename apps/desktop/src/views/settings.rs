//! Settings view: grouped, quiet preference cards.

use less_core::LogLevel;
use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{ButtonKind, ButtonSize, Palette};
use rune::{Align, El, TextStyle, Tx, col, row, text, text_input};

use crate::state::{LessState, ToastKind};
use crate::views::text_field;
use crate::widgets::{action_button, divider, section_header};

pub fn view(s: &LessState, p: &Palette, overlays: &mut Vec<El>) -> El {
    let lang = s.lang;
    let inst = s.selected_instance();
    let ram_value = inst.ram_gb;
    let mut kit = rune_kit::Kit::neutral(true);
    kit.c.bg_accent = p.accent_hover;
    kit.c.border_focus = p.accent_bright;

    let ram_slider = rune_kit::Slider::new("ram-slider", ram_value as f32)
        .range(less_core::MIN_RAM_GB as f32..=less_core::MAX_RAM_GB as f32)
        .step(1.0)
        .fill()
        .label(i18n::tr(lang, Key::SettingsRamTitle))
        .hide_label()
        .value_text(format!("{ram_value} GB"))
        .on_change(|s: &mut LessState, v, _| s.set_ram(v))
        .build(&kit);

    let auto_switch = rune_kit::Switch::new(s.auto_console)
        .label(i18n::tr(lang, Key::SettingsAutoConsole))
        .hide_label()
        .on_toggle_tx(|s: &mut LessState, tx: &mut Tx| s.toggle_auto_console(tx))
        .build(&kit);

    // --- Performance ---
    let ram_card = col()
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
        );

    // --- Java ---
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
                .gap(8.0)
                .child(
                    text(i18n::tr(lang, Key::SettingsJavaPath))
                        .font(text_style::BODY_SEMIBOLD)
                        .color(p.text_strong),
                )
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .gap(8.0)
                        .child(text_field(
                            p,
                            &s.java_path,
                            "java-path",
                            i18n::tr(lang, Key::SettingsJavaPath),
                            "/usr/lib/jvm/java-21-openjdk/bin/java",
                            text_style::mono(12.0, 400.0),
                            |s: &mut LessState| &mut s.java_path,
                        ))
                        .child(action_button(
                            p,
                            "java-detect",
                            i18n::tr(lang, Key::SettingsAutoDetect),
                            None,
                            ButtonKind::Secondary,
                            ButtonSize::Regular,
                            |s: &mut LessState, tx: &mut Tx| {
                                s.add_log(LogLevel::Info, "[System] Auto-detected OpenJDK 21.0.5 LTS (64-bit)");
                                s.toast(i18n::tr(s.lang, Key::SettingsAutoDetectToast), ToastKind::Success);
                                s.arm_timers(tx);
                            },
                        )),
                ),
        )
        .child(divider(p))
        .child(
            col()
                .key("settings-jvm")
                .w_full()
                .px(18.0)
                .py(16.0)
                .gap(8.0)
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .justify_between()
                        .child(
                            text(i18n::tr(lang, Key::SettingsJvmArgs))
                                .font(text_style::BODY_SEMIBOLD)
                                .color(p.text_strong),
                        )
                        .child(
                            text(i18n::tr(lang, Key::SettingsJvmAuto))
                                .font(text_style::CAPTION)
                                .color(p.faint),
                        ),
                )
                .child(
                    text_input(&s.jvm_args, TextStyle::new(12.0, 400.0).mono())
                        .key("jvm-args")
                        .label(i18n::tr(lang, Key::SettingsJvmArgs))
                        .placeholder("-XX:+UseG1GC ...", p.faint)
                        .color(p.text)
                        .w_full()
                        .h(72.0)
                        .px(11.0)
                        .py(9.0)
                        .radius(9.0)
                        .fill(p.field)
                        .border(1.0, p.line)
                        .focus_border(p.accent_bright)
                        .on_edit(|s: &mut LessState| &mut s.jvm_args),
                ),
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
    let launch_card = col()
        .key("settings-console-toggle")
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
                            text(i18n::tr(lang, Key::SettingsAutoConsole))
                                .font(text_style::BODY_SEMIBOLD)
                                .color(p.text_strong),
                        )
                        .child(
                            text(i18n::tr(lang, Key::SettingsAutoConsoleHint))
                                .font(text_style::SMALL)
                                .color(p.muted),
                        ),
                )
                .child(auto_switch),
        );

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
    let language_card = col()
        .key("settings-language")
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
                            text(i18n::tr(lang, Key::SettingsLanguageTitle))
                                .font(text_style::BODY_SEMIBOLD)
                                .color(p.text_strong),
                        )
                        .child(
                            text(i18n::tr(lang, Key::SettingsLanguageHint))
                                .font(text_style::SMALL)
                                .color(p.muted),
                        ),
                )
                .child(language_select),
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
        .child(group(p, i18n::tr(lang, Key::SettingsGroupLaunch), launch_card))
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
