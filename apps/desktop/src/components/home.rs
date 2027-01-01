//! "Chơi" (Play / Home) view: hero for the selected instance, release feed, quick switcher.

use less_core::Nav;
use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{
    ButtonKind, ButtonSize, Icon, Palette, action_button, card, divider, dot, empty_state, icon,
    list_row, placeholder_text, radius, spacing, stat, watermark,
};
use rune::{El, Tx, col, el, row, text};

use super::instance_actions;
use super::instance_summary::instance_summary;
use crate::state::{Dialog, LessState};

mod resources;

/// Renders the home view with the selected instance hero, feed and quick switcher.
///
/// # Arguments
///
/// * `s` - Current launcher state.
/// * `p` - Active UI palette.
///
/// # Returns
///
/// The root column element for the home view.
///
/// # Examples
///
/// ```rust,ignore
/// let home = view(&state, &palette);
/// ```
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
        .children(
            s.selected_instance()
                .is_some()
                .then(|| resources::resources(s, p)),
        )
}

/// Renders the empty-state hero shown when no instance is selected.
///
/// # Arguments
///
/// * `s` - Current launcher state used for language and dialog actions.
/// * `p` - Active UI palette.
///
/// # Returns
///
/// An empty-state element with a create-instance action button.
///
/// # Examples
///
/// ```rust,ignore
/// let hero = hero_empty(&state, &palette);
/// ```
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

/// Renders the selected-instance hero card or the empty-state fallback.
///
/// # Arguments
///
/// * `s` - Current launcher state with the selected instance.
/// * `p` - Active UI palette.
///
/// # Returns
///
/// The hero card element for the selected instance, or the empty hero when none is selected.
///
/// # Examples
///
/// ```rust,ignore
/// let hero = hero(&state, &palette);
/// ```
fn hero(s: &LessState, p: &Palette) -> El {
    let Some(inst) = s.selected_instance() else {
        return hero_empty(s, p);
    };
    let lang = s.lang;
    let loader_color = p.loader_color(inst.loader);
    let last_played = i18n::last_played_label(lang, &inst.last_played);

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
                &[("when", &last_played)],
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
                s.open_instance_folder(&instance.id, tx);
            },
        ))
        .child(instance_actions::more_button(
            p,
            lang,
            "hero-more".into(),
            inst.id.clone(),
            "hero-more".into(),
        ))
        .child(action_button(
            p,
            "hero-customize",
            i18n::tr(lang, Key::HomeCustomize),
            Some(Icon::Sliders),
            ButtonKind::Ghost,
            ButtonSize::Small,
            |s: &mut LessState, _tx: &mut Tx| s.open_instance_settings(),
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

/// Renders the release-news feed card.
///
/// # Arguments
///
/// * `s` - Current launcher state providing localized news items.
/// * `p` - Active UI palette.
///
/// # Returns
///
/// A card element listing each news item with its tag and body.
///
/// # Examples
///
/// ```rust,ignore
/// let feed = feed_card(&state, &palette);
/// ```
fn feed_card(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let news = s.news();
    let mut feed = card(p)
        .key("feed-card")
        .grow(1.0)
        .min_w(0.0)
        .clip_rounded(radius::R2XL)
        .child(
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

/// Renders the quick instance switcher card.
///
/// # Arguments
///
/// * `s` - Current launcher state with the instance list and selection.
/// * `p` - Active UI palette.
///
/// # Returns
///
/// A card element showing up to three recent instances or an empty placeholder.
///
/// # Examples
///
/// ```rust,ignore
/// let quick = quick_card(&state, &palette);
/// ```
fn quick_card(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let mut quick = card(p)
        .key("quick-card")
        .w(330.0)
        .clip_rounded(radius::R2XL)
        .child(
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
                    row()
                        .key("quick-see-all")
                        .role("button")
                        .label(i18n::tr(lang, Key::QuickSeeAll))
                        .focusable(true)
                        .center_y()
                        .hover_group()
                        .on_press(|s: &mut LessState, _tx: &mut Tx| s.switch_view(Nav::Instances))
                        .child(
                            text(i18n::tr(lang, Key::QuickSeeAll))
                                .key("quick-see-all-label")
                                .font(text_style::SM_MED)
                                .color(p.accent_bright)
                                .group_color(p.text_strong)
                                .a11y_hidden(),
                        ),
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
