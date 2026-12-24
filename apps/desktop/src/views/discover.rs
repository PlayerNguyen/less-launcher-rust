//! Discover view: searchable, filterable modpack catalogue with mock installs.

use less_core::ModpackFilter;
use less_ui::text_style;
use less_ui::{ButtonKind, ButtonSize, Palette};
use rune::{El, Tx, col, el, row, text};

use crate::state::LessState;
use crate::views::{grid_rows, search_field};
use crate::widgets::{action_button, placeholder_text, section_header};

pub fn view(s: &LessState, p: &Palette) -> El {
    let filtered = s.filtered_modpacks();
    let body: El = if filtered.is_empty() {
        placeholder_text(p, "Không tìm thấy modpack nào khớp bộ lọc hiện tại.")
    } else {
        let cells = grid_rows(&filtered, 3, 16.0, |_, item| {
            let (idx, pack) = *item;
            modpack_card(s, p, idx, pack)
        });
        col().w_full().gap(16.0).children(cells)
    };

    let mut pills = row().w_full().gap(8.0);
    for filter in ModpackFilter::ALL {
        let active = s.modpack_filter == filter;
        pills = pills.child(
            el()
                .key(format!("filter-{}", filter.label()))
                .role("button")
                .label(filter.label())
                .focusable(true)
                .px(12.0)
                .py(6.0)
                .radius(9999.0)
                .fill(if active { p.accent.alpha(0.15) } else { p.surface_800 })
                .border(1.0, if active { p.accent.alpha(0.3) } else { p.surface_700 })
                .hover(p.surface_700)
                .on_press(move |s: &mut LessState, tx: &mut Tx| {
                    s.modpack_filter = filter;
                    s.arm_timers(tx);
                })
                .child(
                    text(filter.label())
                        .font(text_style::mono(12.0, 500.0))
                        .color(if active { p.accent_hover } else { p.text_muted })
                        .a11y_hidden(),
                ),
        );
    }

    col()
        .key("view-discover")
        .w_full()
        .gap(18.0)
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(16.0)
                .child(section_header(
                    p,
                    "Khám phá Modpack",
                    "Tìm kiếm và cài đặt trực tiếp từ Modrinth & CurseForge.",
                ))
                .child(search_field(
                    p,
                    &s.modpack_query,
                    "modpack-search",
                    "Tìm Modpack",
                    "Tìm Modpack, Fabric, RPG...",
                    280.0,
                    |s: &mut LessState| &mut s.modpack_query,
                )),
        )
        .child(pills)
        .child(body)
}

fn modpack_card(s: &LessState, p: &Palette, idx: usize, pack: &less_core::Modpack) -> El {
    let installed = s.installed(&pack.name);
    let footer_button: El = if installed {
        row()
            .px(12.0)
            .h(30.0)
            .center_y()
            .gap(6.0)
            .radius(8.0)
            .fill(p.accent.alpha(0.12))
            .border(1.0, p.accent.alpha(0.3))
            .child(less_ui::icon(less_ui::Icon::Check, 13.0, p.accent_hover))
            .child(text("Đã thêm").font(text_style::SMALL_SEMIBOLD).color(p.accent_hover))
    } else {
        action_button(
            p,
            format!("install-{}", pack.name),
            "Cài đặt",
            None,
            ButtonKind::Secondary,
            ButtonSize::Small,
            move |s: &mut LessState, tx: &mut Tx| s.install_modpack(idx, tx),
        )
    };

    col()
        .key(format!("modpack-{}", pack.name))
        .w_full()
        .min_h(168.0)
        .padding(16.0)
        .gap(8.0)
        .justify_between()
        .radius(12.0)
        .fill(p.surface_800)
        .border(1.0, p.border_soft)
        .hover(p.surface_700.alpha(0.35))
        .child(
            col()
                .w_full()
                .gap(6.0)
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .justify_between()
                        .child(
                            row()
                                .px(8.0)
                                .py(2.0)
                                .radius(6.0)
                                .fill(p.cyan.alpha(0.10))
                                .border(1.0, p.cyan.alpha(0.25))
                                .child(
                                    text(pack.loader.label())
                                        .font(text_style::mono(10.0, 600.0))
                                        .color(p.cyan),
                                ),
                        )
                        .child(
                            text(format!("{} lượt tải", pack.downloads))
                                .font(text_style::mono(10.0, 500.0))
                                .color(p.text_muted),
                        ),
                )
                .child(text(pack.name.clone()).font(text_style::BODY_SEMIBOLD).color(p.text))
                .child(
                    text(pack.description.clone())
                        .w_full()
                        .wrap()
                        .max_lines(2)
                        .font(text_style::SMALL)
                        .color(p.text_muted),
                ),
        )
        .child(el().w_full().h(1.0).fill(p.border_soft))
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(text(format!("MC {}", pack.version)).font(text_style::mono(11.0, 500.0)).color(p.text_faint))
                .child(footer_button),
        )
}

