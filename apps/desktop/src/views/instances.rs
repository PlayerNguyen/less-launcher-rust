//! Instances view: searchable card grid of installed Minecraft configurations.

use less_core::Instance;
use less_ui::text_style::{self, mono};
use less_ui::{ButtonKind, ButtonSize, Icon, Palette, icon};
use rune::{El, Tx, col, row, text, el};

use crate::state::{Dialog, LessState};
use crate::views::{grid_rows, search_field};
use crate::widgets::{action_button, placeholder_text, section_header};

pub fn view(s: &LessState, p: &Palette) -> El {
    let filtered = s.filtered_instances();
    let body: El = if filtered.is_empty() {
        placeholder_text(p, "Không tìm thấy phiên bản nào khớp với từ khóa.")
    } else {
        let cells = grid_rows(&filtered, 4, 16.0, |_, inst| instance_card(s, p, inst));
        col().w_full().gap(16.0).children(cells)
    };

    col()
        .key("view-instances")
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
                    "Phiên bản (Instances)",
                    "Quản lý các cấu hình Minecraft độc lập của bạn.",
                ))
                .child(
                    row()
                        .center_y()
                        .gap(8.0)
                        .child(search_field(
                            p,
                            &s.instance_query,
                            "instance-search",
                            "Tìm phiên bản",
                            "Tìm phiên bản...",
                            240.0,
                            |s: &mut LessState| &mut s.instance_query,
                        ))
                        .child(action_button(
                            p,
                            "instance-create",
                            "Tạo mới",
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
    let selected = inst.id == s.selected_instance;
    let id = inst.id.clone();
    let border = if selected { p.accent.alpha(0.7) } else { p.border_soft };
    col()
        .key(format!("instance-card-{}", inst.id))
        .role("button")
        .label(format!("Chọn {}", inst.name))
        .focusable(true)
        .w_full()
        .padding(16.0)
        .gap(8.0)
        .radius(12.0)
        .fill(p.surface_800)
        .border(1.0, border)
        .hover(p.surface_700.alpha(0.45))
        .motion(rune::tok::motion::SNAPPY)
        .on_press(move |s: &mut LessState, tx: &mut Tx| s.select_instance(&id, tx))
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(
                    row()
                        .size(40.0, 40.0)
                        .center()
                        .radius(8.0)
                        .fill(p.surface_700)
                        .border(1.0, p.surface_600)
                        .child(icon(Icon::Box, 20.0, p.accent_hover)),
                )
                .child(
                    row()
                        .px(8.0)
                        .py(2.0)
                        .radius(6.0)
                        .fill(p.surface_900)
                        .border(1.0, p.surface_700)
                        .child(text(inst.loader.label()).font(text_style::mono(10.0, 600.0)).color(p.text)),
                ),
        )
        .child(text(inst.name.clone()).font(text_style::BODY_SEMIBOLD).color(p.text).truncate())
        .child(text(inst.meta_label()).font(mono(11.0, 500.0)).color(p.text_muted))
        .child(el().w_full().h(1.0).fill(p.border_soft).mt(6.0))
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(text(inst.playtime_label()).font(text_style::mono(11.0, 500.0)).color(p.text_muted))
                .child(if selected {
                    text("Đang chọn").font(text_style::SMALL_SEMIBOLD).color(p.accent_hover)
                } else {
                    text("Chọn").font(text_style::SMALL).color(p.text_muted)
                }),
        )
}
