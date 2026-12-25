//! "Chơi" (Play / Home) view: hero for the selected instance, release feed, quick switcher.

use less_core::{LogLevel, Nav};
use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{
    ButtonKind, ButtonSize, Icon, Palette, action_button, card, divider, dot, empty_state, icon,
    list_row, placeholder_text, radius, spacing, stat, watermark,
};
use rune::{El, Tx, col, el, row, text};

use super::instance_summary::instance_summary;
use crate::state::{Dialog, LessState, ToastKind};

pub fn view(s: &LessState, p: &Palette) -> El {
    col()
        .key("view-home")
        .w_full()
        .gap(spacing::S5)
        .child(hero(s, p))
        .child(
            row()
                .w_full()
                .gap(spacing::S5)
                .items_start()
                .child(feed_card(s, p))
                .child(quick_card(s, p)),
        )
}

fn hero_empty(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    empty_state(
        p,
        "hero-empty",
        Icon::Box,
        i18n::tr(lang, Key::HomeNoInstancesTitle),
        i18n::tr(lang, Key::HomeNoInstancesBody),
        Some(action_button(
            p,
            "hero-create-instance",
            i18n::tr(lang, Key::HomeCreateInstance),
            Some(Icon::Plus),
            ButtonKind::Primary,
            ButtonSize::Regular,
            |s: &mut LessState, tx: &mut Tx| {
                s.open_dialog(Dialog::CreateInstance);
                s.arm_timers(tx);
            },
        )),
    )
}

fn hero(s: &LessState, p: &Palette) -> El {
    let Some(inst) = s.selected_instance() else {
        return hero_empty(s, p);
    };
    let lang = s.lang;
    let loader_color = p.loader_color(inst.loader);

    let meta = row()
        .center_y()
        .gap(spacing::S2)
        .child(dot(loader_color, 6.0))
        .child(
            text(i18n::loader_label(lang, inst.loader))
                .font(text_style::SM_MED)
                .color(loader_color),
        )
        .child(dot(p.dim, 3.0))
        .child(
            text(format!("Minecraft {}", inst.version))
                .font(text_style::SM)
                .color(p.muted),
        )
        .child(dot(p.dim, 3.0))
        .child(
            text(i18n::tf(
                lang,
                Key::HomeLastPlayed,
                &[("when", &inst.last_played)],
            ))
            .font(text_style::SM)
            .color(p.faint),
        );

    let actions = row()
        .center_y()
        .gap(spacing::S2)
        .child(action_button(
            p,
            "hero-folder",
            i18n::tr(lang, Key::HomeFolder),
            Some(Icon::FolderOpen),
            ButtonKind::Secondary,
            ButtonSize::Small,
            |s: &mut LessState, tx: &mut Tx| {
                let Some(instance) = s.selected_instance().cloned() else {
                    return;
                };
                let folder = match s.instance_game_dir(&instance) {
                    Ok(folder) => folder,
                    Err(error) => {
                        let message = i18n::tf(
                            s.lang,
                            Key::HomeFolderFailed,
                            &[("error", &error)],
                        );
                        s.add_log(
                            LogLevel::Error,
                            format!("[Launcher] Could not open instance folder for {}: {error}", instance.name),
                        );
                        s.toast(message, ToastKind::Warning);
                        s.arm_timers(tx);
                        return;
                    }
                };
                if let Err(error) = std::fs::create_dir_all(&folder) {
                    let error = error.to_string();
                    let message = i18n::tf(
                        s.lang,
                        Key::HomeFolderFailed,
                        &[("error", &error)],
                    );
                    s.add_log(
                        LogLevel::Error,
                        format!(
                            "[Launcher] Could not create instance folder {}: {error}",
                            folder.display()
                        ),
                    );
                    s.toast(message, ToastKind::Warning);
                    s.arm_timers(tx);
                    return;
                }
                match tx.open_path(&folder) {
                    Ok(()) => {
                        s.add_log(
                            LogLevel::Info,
                            format!(
                                "[Launcher] Opening instance folder for {}: {}",
                                instance.name,
                                folder.display()
                            ),
                        );
                        s.toast(i18n::tr(s.lang, Key::HomeFolderToast), ToastKind::Info);
                    }
                    Err(error) => {
                        let error = error.to_string();
                        let message = i18n::tf(
                            s.lang,
                            Key::HomeFolderFailed,
                            &[("error", &error)],
                        );
                        s.add_log(
                            LogLevel::Error,
                            format!(
                                "[Launcher] Could not open instance folder {}: {error}",
                                folder.display()
                            ),
                        );
                        s.toast(message, ToastKind::Warning);
                    }
                }
                s.arm_timers(tx);
            },
        ))
        .child(action_button(
            p,
            "hero-customize",
            i18n::tr(lang, Key::HomeCustomize),
            Some(Icon::Sliders),
            ButtonKind::Ghost,
            ButtonSize::Small,
            |s: &mut LessState, _tx: &mut Tx| s.switch_view(Nav::Settings),
        ));

    let stats = row()
        .w_full()
        .gap(spacing::S4)
        .pt(spacing::S5)
        .border_sides([1.0, 0.0, 0.0, 0.0], p.line_soft)
        .child(stat(
            p,
            i18n::tr(lang, Key::StatRam),
            inst.ram_label(),
            p.accent_bright,
        ))
        .child(stat(
            p,
            i18n::tr(lang, Key::StatLoader),
            i18n::loader_label(lang, inst.loader).to_string(),
            p.text_strong,
        ))
        .child(stat(
            p,
            i18n::tr(lang, Key::StatPlaytime),
            i18n::playtime_label(lang, inst.playtime_hours),
            p.text_strong,
        ))
        .child(stat(
            p,
            i18n::tr(lang, Key::StatJava),
            "JDK 21 LTS".into(),
            p.text_strong,
        ));

    card(p)
        .key("hero")
        .w_full()
        .clip_rounded(radius::R2XL)
        .child(
            row()
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .justify_end()
                .items_center()
                .pr(spacing::S12)
                .child(watermark(Icon::Box, 320.0, p.accent_bright.alpha(0.05))),
        )
        .child(
            col()
                .padding(spacing::S7)
                .gap(spacing::S5)
                .child(
                    row()
                        .w_full()
                        .items_start()
                        .justify_between()
                        .gap(spacing::S4)
                        .child(
                            col()
                                .grow(1.0)
                                .min_w(0.0)
                                .gap(spacing::S2_5)
                                .child(meta)
                                .child(
                                    text(inst.name.clone())
                                        .font(text_style::XXL)
                                        .color(p.text_strong),
                                )
                                .child(
                                    text(inst.description.clone())
                                        .w_full()
                                        .max_w(620.0)
                                        .wrap()
                                        .font(text_style::BASE.lh(21.0))
                                        .color(p.muted),
                                ),
                        )
                        .child(actions),
                )
                .child(stats),
        )
}

fn feed_card(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let news = s.news();
    let mut feed = card(p).key("feed-card").grow(1.0).min_w(0.0).child(
        row()
            .w_full()
            .px(spacing::S5)
            .pt(spacing::S4)
            .pb(spacing::S3_5)
            .center_y()
            .justify_between()
            .child(
                row()
                    .center_y()
                    .gap(spacing::S2)
                    .child(icon(Icon::Newspaper, 15.0, p.accent_bright))
                    .child(
                        text(i18n::tr(lang, Key::FeedTitle))
                            .font(text_style::BASE_SEMIBOLD)
                            .color(p.text_strong),
                    ),
            )
            .child(
                text(i18n::tf(
                    lang,
                    Key::FeedCount,
                    &[("count", &news.len().to_string())],
                ))
                .font(text_style::CAPTION)
                .color(p.faint),
            ),
    );
    for item in news {
        let is_new = item.tag == i18n::tr(lang, Key::NewsTagNew);
        feed = feed.child(divider(p)).child(
            col()
                .w_full()
                .px(spacing::S5)
                .py(spacing::S3_5)
                .gap(spacing::S1)
                .hover(p.card_hover)
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .justify_between()
                        .gap(spacing::S3)
                        .child(
                            text(item.title)
                                .font(text_style::SM_SEMIBOLD)
                                .color(p.text)
                                .grow(1.0)
                                .truncate(),
                        )
                        .child(text(item.tag).font(text_style::CAPTION).color(if is_new {
                            p.accent_bright
                        } else {
                            p.faint
                        })),
                )
                .child(
                    text(item.body)
                        .w_full()
                        .wrap()
                        .font(text_style::SM.lh(18.0))
                        .color(p.muted),
                ),
        );
    }
    feed
}

fn quick_card(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let mut quick = card(p).key("quick-card").w(330.0).child(
        row()
            .w_full()
            .px(spacing::S4)
            .pt(spacing::S4)
            .pb(spacing::S3)
            .center_y()
            .justify_between()
            .child(
                text(i18n::tr(lang, Key::QuickTitle))
                    .font(text_style::BASE_SEMIBOLD)
                    .color(p.text_strong),
            )
            .child(
                text(i18n::tr(lang, Key::QuickSeeAll))
                    .font(text_style::SM_MED)
                    .color(p.accent_bright)
                    .hover(p.text_strong)
                    .on_press(|s: &mut LessState, _tx: &mut Tx| s.switch_view(Nav::Instances)),
            ),
    );
    if s.instances.is_empty() {
        quick = quick.child(divider(p)).child(
            el().padding(spacing::S4)
                .child(placeholder_text(p, i18n::tr(lang, Key::QuickEmpty))),
        );
        return quick;
    }
    for inst in s.instances.iter().take(3) {
        quick = quick.child(divider(p));
        let id = inst.id.clone();
        let selected = inst.id == s.selected_instance;
        let hue = p.loader_color(inst.loader);
        quick = quick.child(
            list_row(p)
                .key(format!("quick-{}", inst.id))
                .role("button")
                .label(i18n::tf(
                    lang,
                    Key::SelectInstanceLabel,
                    &[("name", &inst.name)],
                ))
                .focusable(true)
                .padding(spacing::S2_5)
                .pl(spacing::S4)
                .pr(spacing::S4)
                .gap(spacing::S2_5)
                .radius(radius::NONE)
                .justify_between()
                .on_press(move |s: &mut LessState, tx: &mut Tx| s.select_instance(&id, tx))
                .child(instance_summary(
                    p,
                    &inst.name,
                    &format!(
                        "{}  ·  {}",
                        i18n::loader_label(lang, inst.loader),
                        inst.version
                    ),
                    selected,
                    hue,
                    32.0,
                    15.0,
                ))
                .child(if selected {
                    dot(p.accent_bright, 6.0)
                } else {
                    icon(Icon::ChevronRight, 14.0, p.dim)
                }),
        );
    }
    quick
}
