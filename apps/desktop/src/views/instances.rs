//! Instances view: searchable card grid of installed Minecraft configurations.

use less_core::Instance;
use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{ButtonKind, ButtonSize, Icon, Palette, dot, icon, watermark};
use rune::{El, Tx, col, el, row, text};

use crate::state::{Dialog, LessState};
use crate::views::{grid_rows, search_field};
use crate::widgets::{action_button, placeholder_text, section_header};

pub fn view(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let filtered = s.filtered_instances();
    let subtitle = i18n::tf(
        lang,
        Key::InstancesSubtitle,
        &[("name", &s.active_account().username)],
    );
    let body: El = if s.instances.is_empty() {
        placeholder_text(p, i18n::tr(lang, Key::InstancesEmptyNone))
    } else if filtered.is_empty() {
        placeholder_text(p, i18n::tr(lang, Key::InstancesEmpty))
    } else {
        let cells = grid_rows(&filtered, 4, 16.0, |_, inst| instance_card(s, p, inst));
        col().w_full().gap(16.0).children(cells)
    };

    col()
        .key("view-instances")
        .w_full()
        .gap(20.0)
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(16.0)
                .child(section_header(
                    p,
                    i18n::tr(lang, Key::InstancesTitle),
                    &subtitle,
                ))
                .child(
                    row()
                        .center_y()
                        .gap(8.0)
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

fn instance_card(s: &LessState, p: &Palette, inst: &&Instance) -> El {
    let lang = s.lang;
    let selected = inst.id == s.selected_instance;
    let hue = p.loader_color(inst.loader);
    let id = inst.id.clone();
    let border = if selected { p.accent_bright.alpha(0.45) } else { p.line_soft };

    col()
        .key(format!("instance-card-{}", inst.id))
        .role("button")
        .label(i18n::tf(lang, Key::SelectInstanceLabel, &[("name", &inst.name)]))
        .focusable(true)
        .w_full()
        .radius(14.0)
        .fill(p.card)
        .border(1.0, border)
        .clip_rounded(14.0)
        .hover(p.card_hover)
        .motion(rune::tok::motion::SNAPPY)
        .on_press(move |s: &mut LessState, tx: &mut Tx| s.select_instance(&id, tx))
        .child(
            row()
                .w_full()
                .h(70.0)
                .px(14.0)
                .center_y()
                .justify_between()
                .fill(hue.alpha(0.08))
                .child(
                    row()
                        .center_y()
                        .gap(10.0)
                        .child(
                            el()
                                .size(34.0, 34.0)
                                .radius(9.0)
                                .center()
                                .fill(hue.alpha(0.15))
                                .child(icon(Icon::Box, 17.0, hue)),
                        )
                        .child(
                            col()
                                .gap(1.0)
                                .child(text(i18n::loader_label(lang, inst.loader)).font(text_style::SMALL_SEMIBOLD).color(hue))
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
                .px(16.0)
                .pt(14.0)
                .pb(14.0)
                .gap(5.0)
                .child(text(inst.name.clone()).font(text_style::TITLE).color(p.text_strong).truncate())
                .child(
                    text(format!("{}  ·  {}", inst.ram_label(), i18n::playtime_label(lang, inst.playtime_hours)))
                        .font(text_style::SMALL)
                        .color(p.muted),
                )
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .justify_between()
                        .pt(12.0)
                        .mt(8.0)
                        .border_sides([1.0, 0.0, 0.0, 0.0], p.line_soft)
                        .child(
                            text(i18n::tf(lang, Key::HomeLastPlayed, &[("when", &inst.last_played)]))
                                .font(text_style::CAPTION)
                                .color(p.faint),
                        )
                        .child(if selected {
                            row()
                                .center_y()
                                .gap(6.0)
                                .child(dot(p.accent_bright, 6.0))
                                .child(text(i18n::tr(lang, Key::InstancesSelected)).font(text_style::SMALL_MED).color(p.accent_bright))
                        } else {
                            row().child(text(i18n::tr(lang, Key::InstancesChoose)).font(text_style::SMALL).color(p.faint))
                        }),
                ),
        )
}
