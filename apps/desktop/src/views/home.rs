//! "Chơi" (Play / Home) view: hero banner for the selected instance, release feed, quick switcher.

use less_core::{LogLevel, Nav};
use less_ui::{ButtonKind, ButtonSize, Icon, Palette, icon};
use less_ui::text_style;
use rune::{Color, El, Tx, col, el, row, text};

use crate::state::{LessState, ToastKind};
use crate::widgets::{action_button, placeholder_text};

pub fn view(s: &LessState, p: &Palette) -> El {
    col()
        .key("view-home")
        .w_full()
        .gap(18.0)
        .child(hero(s, p))
        .child(
            row()
                .w_full()
                .gap(16.0)
                .items_start()
                .child(feed_card(s, p))
                .child(quick_card(s, p)),
        )
}

fn hero(s: &LessState, p: &Palette) -> El {
    let inst = s.selected_instance();
    let badges = row()
        .center_y()
        .gap(8.0)
        .child(
            el()
                .px(8.0)
                .py(2.0)
                .radius(9999.0)
                .fill(p.accent.alpha(0.15))
                .border(1.0, p.accent.alpha(0.3))
                .child(text(inst.loader.label()).font(text_style::mono(11.0, 600.0)).color(p.accent_hover)),
        )
        .child(
            el()
                .px(8.0)
                .py(2.0)
                .radius(9999.0)
                .fill(p.surface_700)
                .border(1.0, p.surface_600)
                .child(text(inst.version.clone()).font(text_style::mono(11.0, 500.0)).color(p.text)),
        )
        .child(
            el()
                .px(8.0)
                .py(2.0)
                .radius(9999.0)
                .fill(p.surface_900.alpha(0.7))
                .border(1.0, p.surface_700)
                .child(
                    text(format!("Lần chơi cuối: {}", inst.last_played))
                        .font(text_style::mono(11.0, 500.0))
                        .color(p.text_muted),
                ),
        );

    let actions = row()
        .center_y()
        .gap(8.0)
        .child(action_button(
            p,
            "hero-folder",
            "Thư mục",
            Some(Icon::FolderOpen),
            ButtonKind::Secondary,
            ButtonSize::Small,
            |s: &mut LessState, tx: &mut Tx| {
                let name = s.selected_instance().name.clone();
                s.add_log(LogLevel::Info, format!("[Launcher] Opening instance folder for {name}..."));
                s.toast("Đang mở thư mục phiên bản...", ToastKind::Info);
                s.arm_timers(tx);
            },
        ))
        .child(action_button(
            p,
            "hero-customize",
            "Tùy chỉnh",
            Some(Icon::Sliders),
            ButtonKind::Secondary,
            ButtonSize::Small,
            |s: &mut LessState, _tx: &mut Tx| s.switch_view(Nav::Settings),
        ));

    let stats = row()
        .w_full()
        .gap(12.0)
        .padding(0.0)
        .pt(16.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], p.border_soft)
        .child(stat(p, "RAM cấp phát", inst.ram_label(), p.accent_hover))
        .child(stat(p, "Mod Loader", inst.loader.label().to_string(), p.text))
        .child(stat(p, "Thời gian chơi", inst.playtime_label(), p.text))
        .child(stat(p, "Môi trường Java", "JDK 21 LTS".into(), p.cyan));

    col()
        .key("hero")
        .w_full()
        .radius(16.0)
        .fill(p.surface_800)
        .border(1.0, p.border_soft)
        .clip_rounded(16.0)
        .child(
            // Decorative accents painted behind the content.
            row()
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .child(el().size(240.0, 240.0).radius(120.0).fill(p.accent.alpha(0.10)).absolute(-70.0, -90.0))
                .child(el().size(200.0, 200.0).radius(100.0).fill(p.cyan.alpha(0.08)).absolute(120.0, 130.0))
                .inert()
                .a11y_hidden(),
        )
        .child(
            col()
                .padding(28.0)
                .gap(18.0)
                .child(
                    row()
                        .w_full()
                        .items_start()
                        .justify_between()
                        .gap(16.0)
                        .child(
                            col()
                                .grow(1.0)
                                .min_w(0.0)
                                .gap(8.0)
                                .child(badges)
                                .child(text(inst.name.clone()).font(text_style::HERO).color(p.text_strong))
                                .child(
                                    text(inst.description.clone())
                                        .w_full()
                                        .max_w(640.0)
                                        .wrap()
                                        .font(text_style::BODY)
                                        .color(p.text_muted),
                                ),
                        )
                        .child(actions),
                )
                .child(stats),
        )
}

fn stat(p: &Palette, label: &str, value: String, color: Color) -> El {
    col()
        .grow(1.0)
        .min_w(0.0)
        .gap(3.0)
        .child(text(label).font(text_style::CAPTION).color(p.text_muted))
        .child(text(value).font(text_style::mono(13.0, 600.0)).color(color))
}

fn feed_card(s: &LessState, p: &Palette) -> El {
    let mut card = col()
        .key("feed-card")
        .grow(1.0)
        .min_w(0.0)
        .padding(20.0)
        .gap(12.0)
        .radius(12.0)
        .fill(p.surface_800)
        .border(1.0, p.border_soft)
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(
                    row()
                        .center_y()
                        .gap(8.0)
                        .child(icon(Icon::Newspaper, 16.0, p.accent_hover))
                        .child(text("Ghi chú phát hành & Cập nhật").font(text_style::BODY_SEMIBOLD).color(p.text)),
                )
                .child(text("FEED_SKELETON").font(text_style::mono(10.0, 500.0)).color(p.text_faint)),
        );
    for item in s.news() {
        card = card.child(
            col()
                .w_full()
                .padding(14.0)
                .gap(4.0)
                .radius(8.0)
                .fill(p.surface_850)
                .border(1.0, p.border_soft)
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .justify_between()
                        .gap(12.0)
                        .child(text(item.title).font(text_style::SMALL_SEMIBOLD).color(p.text).grow(1.0).truncate())
                        .child(text(item.tag).font(text_style::mono(10.0, 500.0)).color(p.accent_hover)),
                )
                .child(text(item.body).w_full().wrap().font(text_style::SMALL).color(p.text_muted)),
        );
    }
    card
}

fn quick_card(s: &LessState, p: &Palette) -> El {
    let mut card = col()
        .key("quick-card")
        .w(320.0)
        .padding(20.0)
        .gap(12.0)
        .radius(12.0)
        .fill(p.surface_800)
        .border(1.0, p.border_soft)
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(
                    row()
                        .center_y()
                        .gap(8.0)
                        .child(icon(Icon::Zap, 16.0, p.cyan))
                        .child(text("Chuyển nhanh").font(text_style::BODY_SEMIBOLD).color(p.text)),
                )
                .child(
                    text("Xem tất cả")
                        .font(text_style::CAPTION)
                        .color(p.accent_hover)
                        .on_press(|s: &mut LessState, _tx: &mut Tx| s.switch_view(Nav::Instances)),
                ),
        );
    for inst in s.instances.iter().take(3) {
        let id = inst.id.clone();
        let selected = inst.id == s.selected_instance;
        card = card.child(
            row()
                .key(format!("quick-{}", inst.id))
                .role("button")
                .label(format!("Chọn {}", inst.name))
                .focusable(true)
                .w_full()
                .padding(10.0)
                .center_y()
                .justify_between()
                .gap(8.0)
                .radius(8.0)
                .fill(p.surface_850)
                .border(1.0, if selected { p.accent.alpha(0.45) } else { p.border_soft })
                .hover(p.surface_700)
                .on_press(move |s: &mut LessState, tx: &mut Tx| s.select_instance(&id, tx))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(text(inst.name.clone()).font(text_style::SMALL_SEMIBOLD).color(p.text).truncate().a11y_hidden())
                        .child(
                            text(format!("{} • {}", inst.loader.label(), inst.version))
                                .font(text_style::mono(10.0, 500.0))
                                .color(p.text_faint)
                                .a11y_hidden(),
                        ),
                )
                .child(icon(Icon::ChevronRight, 15.0, p.text_faint)),
        );
    }
    if s.instances.is_empty() {
        card = card.child(placeholder_text(p, "Chưa có phiên bản nào."));
    }
    card
}
