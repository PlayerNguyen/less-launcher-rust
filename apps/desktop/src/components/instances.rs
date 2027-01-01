//! Instances view: searchable card grid of installed Minecraft configurations.

use less_core::Instance;
use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{
    ButtonKind, ButtonSize, Icon, Palette, action_button, card, control, dot, icon, motion,
    placeholder_text, radius, spacing, watermark,
};
use rune::{El, Tx, col, el, row, text};

use super::grid_rows::grid_rows;
use super::instance_actions;
use crate::state::{Dialog, LessState};
use less_ui::search_field;
use less_ui::section_header;

const WIDE_GRID_BREAKPOINT: f32 = 1240.0;

/// Chooses the number of instance grid columns for a window width.
///
/// # Arguments
///
/// * `window_width` - Available window width in logical pixels.
///
/// # Returns
///
/// `4` for wide windows and `3` otherwise.
///
/// # Examples
///
/// ```rust,ignore
/// let columns = grid_columns(1440.0);
/// assert_eq!(columns, 4);
/// ```
fn grid_columns(window_width: f32) -> usize {
    if window_width < WIDE_GRID_BREAKPOINT {
        3
    } else {
        4
    }
}

/// Renders the searchable instances grid view.
///
/// # Arguments
///
/// * `s` - Current launcher state with instances, filter query and active account.
/// * `p` - Active UI palette.
/// * `window_width` - Available window width used for responsive column count.
///
/// # Returns
///
/// The root column element for the instances view.
///
/// # Examples
///
/// ```rust,ignore
/// let view = view(&state, &palette, 1440.0);
/// ```
pub fn view(s: &LessState, p: &Palette, window_width: f32) -> El {
    let lang = s.lang;
    let filtered = s.filtered_instances();
    let subtitle = i18n::tf(
        lang,
        Key::InstancesSubtitle,
        &[("name", &s.active_account().username)],
    );
    let columns = grid_columns(window_width);
    let body: El = if s.instances.is_empty() {
        placeholder_text(p, i18n::tr(lang, Key::InstancesEmptyNone))
    } else if filtered.is_empty() {
        placeholder_text(p, i18n::tr(lang, Key::InstancesEmpty))
    } else {
        let cells = grid_rows(&filtered, columns, spacing::S4, |_, inst| {
            instance_card(s, p, inst)
        });
        col().w_full().gap(spacing::S4).children(cells)
    };

    col()
        .key("view-instances")
        .w_full()
        .gap(spacing::S5)
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(spacing::S4)
                .child(section_header(
                    p,
                    i18n::tr(lang, Key::InstancesTitle),
                    &subtitle,
                ))
                .child(
                    row()
                        .center_y()
                        .gap(spacing::S2)
                        .child(search_field(
                            p,
                            &s.instance_query,
                            "instance-search",
                            i18n::tr(lang, Key::InstancesSearchLabel),
                            i18n::tr(lang, Key::InstancesSearchPlaceholder),
                            240.0,
                            |s: &mut LessState| &mut s.instance_query,
                        ))
                        .child(action_button(
                            p,
                            "instance-create",
                            i18n::tr(lang, Key::InstancesCreate),
                            Some(Icon::Plus),
                            ButtonKind::Primary,
                            ButtonSize::Regular,
                            |s: &mut LessState, tx: &mut Tx| {
                                s.open_dialog(Dialog::CreateInstance);
                                s.arm_timers(tx);
                            },
                        )),
                ),
        )
        .child(body)
}

/// Renders one selectable instance card in the instances grid.
///
/// # Arguments
///
/// * `s` - Current launcher state used for language and selection.
/// * `p` - Active UI palette.
/// * `inst` - Borrowed reference to the instance to render.
///
/// # Returns
///
/// A card element showing loader, version, name, RAM, playtime and actions.
///
/// # Examples
///
/// ```rust,ignore
/// let card = instance_card(&state, &palette, &&instance);
/// ```
fn instance_card(s: &LessState, p: &Palette, inst: &&Instance) -> El {
    let lang = s.lang;
    let selected = inst.id == s.selected_instance;
    let hue = p.loader_color(inst.loader);
    let last_played = i18n::last_played_label(lang, &inst.last_played);
    let id = inst.id.clone();
    let border = if selected {
        p.accent_bright.alpha(0.45)
    } else {
        p.line_soft
    };

    card(p)
        .key(format!("instance-card-{}", inst.id))
        .role("button")
        .label(i18n::tf(
            lang,
            Key::SelectInstanceLabel,
            &[("name", &inst.name)],
        ))
        .focusable(true)
        .w_full()
        .border(control::BORDER, border)
        .clip_rounded(radius::R2XL)
        .hover(p.card_hover)
        .motion(motion::SNAPPY)
        .on_press(move |s: &mut LessState, tx: &mut Tx| s.select_instance(&id, tx))
        .child(
            row()
                .w_full()
                .h(70.0)
                .px(spacing::S3_5)
                .center_y()
                .justify_between()
                .fill(hue.alpha(0.08))
                .child(
                    row()
                        .center_y()
                        .gap(spacing::S2_5)
                        .child(
                            el().size(34.0, 34.0)
                                .radius(radius::LG)
                                .center()
                                .fill(hue.alpha(0.15))
                                .child(icon(Icon::Box, 17.0, hue)),
                        )
                        .child(
                            col()
                                .gap(spacing::PX)
                                .child(
                                    text(i18n::loader_label(lang, inst.loader))
                                        .font(text_style::SM_SEMIBOLD)
                                        .color(hue),
                                )
                                .child(
                                    text(format!("Minecraft {}", inst.version))
                                        .font(text_style::CAPTION)
                                        .color(p.faint),
                                ),
                        ),
                )
                .child(watermark(Icon::Box, 56.0, hue.alpha(0.22))),
        )
        .child(
            col()
                .w_full()
                .px(spacing::S4)
                .py(spacing::S3_5)
                .gap(spacing::S1_5)
                .child(
                    text(inst.name.clone())
                        .font(text_style::LG)
                        .color(p.text_strong)
                        .truncate(),
                )
                .child(
                    text(format!(
                        "{}  ·  {}",
                        inst.ram_label(),
                        i18n::playtime_label(lang, inst.playtime_hours)
                    ))
                    .font(text_style::SM)
                    .color(p.muted),
                )
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .justify_between()
                        .gap(spacing::S2)
                        .pt(spacing::S3)
                        .mt(spacing::S2)
                        .border_sides([control::BORDER, 0.0, 0.0, 0.0], p.line_soft)
                        .child(
                            text(i18n::tf(
                                lang,
                                Key::HomeLastPlayed,
                                &[("when", &last_played)],
                            ))
                            .font(text_style::CAPTION)
                            .color(p.faint)
                            .grow(1.0)
                            .min_w(0.0)
                            .truncate(),
                        )
                        .children(selected.then(|| dot(p.accent_bright, 6.0)))
                        .child(instance_actions::more_button(
                            p,
                            lang,
                            format!("instance-more-{}", inst.id),
                            inst.id.clone(),
                            format!("instance-more-{}", inst.id),
                        )),
                ),
        )
}
