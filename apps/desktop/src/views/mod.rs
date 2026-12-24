//! Root view: title bar, sidebar, scrollable content, launch bar and overlays.

mod accounts;
mod console;
mod discover;
mod home;
mod instances;
mod onboarding;
mod overlays;
mod settings;

use less_core::Nav;
use less_ui::text_style;
use less_ui::{Icon, Palette, icon, progress_bar};
use rune::{Align, Color, Cx, El, ScrollSpec, TextStyle, Tx, col, el, row, text, text_input};

use crate::state::{LessState, ToastKind};
use crate::widgets::{caption_mono, logo_mark, nav_item, status_badge, titlebar_icon_button, version_badge};

pub fn view(s: &LessState, _cx: &mut Cx<LessState>) -> El {
    let p = Palette::dark();
    if !s.onboarded {
        return onboarding::view(s, &p);
    }
    let content = match s.nav {
        Nav::Home => home::view(s, &p),
        Nav::Instances => instances::view(s, &p),
        Nav::Discover => discover::view(s, &p),
        Nav::Accounts => accounts::view(s, &p),
        Nav::Console => console::view(s, &p),
        Nav::Settings => settings::view(s, &p),
    };
    let screen = col()
        .key("app-window")
        .w_full()
        .h_full()
        .fill(p.surface_900)
        .child(titlebar(&p))
        .child(el().w_full().h(1.0).fill(p.border_soft))
        .child(
            row()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .child(sidebar(s, &p))
                .child(
                    col()
                        .grow(1.0)
                        .min_h(0.0)
                        .fill(p.surface_900)
                        .child(
                            col()
                                .key("content-scroll")
                                .grow(1.0)
                                .min_h(0.0)
                                .scroll(ScrollSpec::default())
                                .padding(24.0)
                                .gap(18.0)
                                .child(content),
                        )
                        .child(el().w_full().h(1.0).fill(p.border_soft))
                        .child(launch_bar(s, &p)),
                ),
        );

    let mut overlays = Vec::new();
    if s.dialog != crate::state::Dialog::None {
        overlays.push(overlays::dialog(s, &p));
    }
    if s.instance_menu_open {
        overlays.extend(overlays::instance_menu(s, &p));
    }
    if !s.toasts.is_empty() {
        overlays.push(overlays::toasts(s, &p));
    }
    el()
        .key("less-root")
        .w_full()
        .h_full()
        .child(screen.w_full().h_full())
        .children(overlays)
}

fn titlebar(p: &Palette) -> El {
    row()
        .key("titlebar")
        .w_full()
        .h(40.0)
        .px(12.0)
        .center_y()
        .justify_between()
        .fill(p.surface_850)
        .window_drag()
        .child(
            row()
                .center_y()
                .gap(10.0)
                .child(logo_mark(p, 20.0))
                .child(text("LESS LAUNCHER").font(text_style::BRAND).color(p.text_strong))
                .child(version_badge(p))
                .child(status_badge(p)),
        )
        .child(
            row()
                .center_y()
                .gap(4.0)
                .child(titlebar_icon_button(p, "win-min", "Thu nhỏ", Icon::Minus, false, |s: &mut LessState, tx: &mut Tx| {
                    s.toast("Đã thu nhỏ cửa sổ (mô phỏng)", ToastKind::Info);
                    s.arm_timers(tx);
                }))
                .child(titlebar_icon_button(p, "win-max", "Phóng to", Icon::Square, false, |_s: &mut LessState, tx: &mut Tx| {
                    tx.toggle_maximized();
                }))
                .child(titlebar_icon_button(p, "win-close", "Đóng", Icon::X, true, |s: &mut LessState, tx: &mut Tx| {
                    s.toast("Đã chặn đóng cửa sổ trong chế độ Skeleton", ToastKind::Warning);
                    s.arm_timers(tx);
                })),
        )
}

fn sidebar(s: &LessState, p: &Palette) -> El {
    let nav = |key: &'static str, label: &'static str, glyph: Icon, target: Nav, badge: Option<usize>| {
        nav_item(p, key, label, glyph, s.nav == target, badge, move |s: &mut LessState, _tx: &mut Tx| {
            s.switch_view(target);
        })
    };
    let account = s.active_account();
    let account_card = row()
        .key("sidebar-account")
        .role("button")
        .label(format!("Tài khoản: {}", account.username))
        .focusable(true)
        .w_full()
        .padding(8.0)
        .gap(10.0)
        .center_y()
        .radius(8.0)
        .fill(p.surface_800)
        .border(1.0, p.border_soft)
        .hover(p.surface_700)
        .on_press(|s: &mut LessState, _tx: &mut Tx| s.switch_view(Nav::Accounts))
        .child(
            el()
                .size(32.0, 32.0)
                .radius(6.0)
                .center()
                .fill(p.accent.alpha(0.2))
                .border(1.0, p.accent.alpha(0.3))
                .child(
                    text(account.initials())
                        .font(text_style::mono(11.0, 700.0))
                        .color(p.accent_hover)
                        .a11y_hidden(),
                ),
        )
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(1.0)
                .child(text(account.username.clone()).font(text_style::SMALL_SEMIBOLD).color(p.text_strong).truncate().a11y_hidden())
                .child(text(account.kind.label()).font(text_style::mono(10.0, 500.0)).color(p.accent_hover).truncate().a11y_hidden()),
        );

    col()
        .key("sidebar")
        .w(224.0)
        .h_full()
        .fill(p.surface_850)
        .border_sides([0.0, 0.0, 0.0, 1.0], p.border_soft)
        .justify_between()
        .child(
            col()
                .padding(12.0)
                .gap(4.0)
                .child(nav("home", "Chơi", Icon::Home, Nav::Home, None))
                .child(nav("instances", "Phiên bản", Icon::Layers, Nav::Instances, None))
                .child(nav("discover", "Khám phá Modpack", Icon::Compass, Nav::Discover, None))
                .child(nav("accounts", "Tài khoản", Icon::Users, Nav::Accounts, None))
                .child(nav("console", "Nhật ký", Icon::Terminal, Nav::Console, Some(s.logs.len())))
                .child(nav("settings", "Cài đặt", Icon::Settings, Nav::Settings, None)),
        )
        .child(
            col()
                .padding(12.0)
                .border_sides([1.0, 0.0, 0.0, 0.0], p.border_soft)
                .child(account_card),
        )
}

fn launch_bar(s: &LessState, p: &Palette) -> El {
    let phase = s.launch.phase();
    let inst = s.selected_instance();

    let trigger = row()
        .key("instance-trigger")
        .role("button")
        .label("Chọn phiên bản")
        .focusable(true)
        .padding(6.0)
        .gap(8.0)
        .center_y()
        .radius(8.0)
        .hover(p.surface_700)
        .on_press(|s: &mut LessState, tx: &mut Tx| s.toggle_instance_menu(tx))
        .child(
            row()
                .center_y()
                .gap(6.0)
                .child(text(inst.name.clone()).font(text_style::BODY_SEMIBOLD).color(p.text_strong).truncate())
                .child(icon(Icon::ChevronDown, 14.0, p.text_faint)),
        );

    let left = row()
        .center_y()
        .gap(12.0)
        .min_w(0.0)
        .child(
            el()
                .size(40.0, 40.0)
                .radius(8.0)
                .center()
                .fill(p.surface_700)
                .border(1.0, p.surface_600)
                .shrink()
                .child(icon(Icon::Package, 20.0, p.accent_hover)),
        )
        .child(
            col()
                .gap(2.0)
                .min_w(0.0)
                .child(caption_mono("PHIÊN BẢN ĐANG CHỌN", p.text_muted))
                .child(trigger),
        );

    let running = phase.is_running();
    let busy = phase.is_busy();
    let (bg, hover, fg, glyph) = if running {
        (p.rose, p.rose_soft, p.surface_950, Icon::Square)
    } else if busy {
        (p.accent.alpha(0.7), p.accent.alpha(0.7), p.surface_950, Icon::Play)
    } else {
        (p.accent, p.accent_hover, p.surface_950, Icon::Play)
    };
    let play = row()
        .key("play-btn")
        .role("button")
        .label(phase.button_label())
        .focusable(true)
        .h(46.0)
        .px(28.0)
        .gap(8.0)
        .center_y()
        .radius(10.0)
        .fill(bg)
        .hover(hover)
        .press(p.accent_hover)
        .shadow(8.0, 20.0, if running { p.rose.alpha(0.25) } else { p.accent.alpha(0.25) })
        .motion(rune::tok::motion::SNAPPY)
        .on_press(|s: &mut LessState, tx: &mut Tx| s.handle_launch(tx))
        .child(icon(glyph, 15.0, fg))
        .child(text(phase.button_label()).font(text_style::mono(13.0, 700.0)).color(fg).a11y_hidden());

    let right = row()
        .center_y()
        .gap(16.0)
        .child(
            col()
                .items_end()
                .gap(2.0)
                .child(text(phase.status_label()).font(text_style::mono(12.0, 500.0)).color(p.text))
                .child(
                    text(format!("RAM: {} • JDK 21", inst.ram_label()))
                        .font(text_style::mono(10.0, 500.0))
                        .color(p.text_faint),
                ),
        )
        .child(play);

    col()
        .key("launch-bar")
        .w_full()
        .fill(p.surface_850)
        .child(progress_bar(p, s.launch.progress(), 2.0))
        .child(
            row()
                .w_full()
                .h(76.0)
                .px(24.0)
                .center_y()
                .justify_between()
                .gap(16.0)
                .child(left)
                .child(right),
        )
}

/// Shared styled single-line input.
pub fn text_field<S: 'static>(
    p: &Palette,
    edit: &rune::TextEdit,
    key: &'static str,
    label: &'static str,
    placeholder: &str,
    style: TextStyle,
    lens: for<'a> fn(&'a mut S) -> &'a mut rune::TextEdit,
) -> El {
    text_input(edit, style)
        .key(key)
        .label(label)
        .placeholder(placeholder, p.text_faint)
        .color(p.text)
        .grow(1.0)
        .shrink()
        .h(36.0)
        .px(10.0)
        .radius(8.0)
        .fill(p.surface_900)
        .border(1.0, p.border)
        .focus_border(p.accent)
        .align_y(Align::Center)
        .on_edit(lens)
}

/// Search input with a leading icon and outer frame.
pub fn search_field<S: 'static>(
    p: &Palette,
    edit: &rune::TextEdit,
    key: &'static str,
    label: &'static str,
    placeholder: &str,
    width: f32,
    lens: for<'a> fn(&'a mut S) -> &'a mut rune::TextEdit,
) -> El {
    row()
        .w(width)
        .h(36.0)
        .px(10.0)
        .gap(8.0)
        .center_y()
        .radius(8.0)
        .fill(p.surface_800)
        .border(1.0, p.surface_700)
        .child(icon(Icon::Search, 14.0, p.text_faint))
        .child(
            text_input(edit, TextStyle::new(12.0, 400.0))
                .key(key)
                .label(label)
                .placeholder(placeholder, p.text_faint)
                .color(p.text)
                .grow(1.0)
                .shrink()
                .h(34.0)
                .px(0.0)
                .fill(Color::TRANSPARENT)
                .border(0.0, Color::TRANSPARENT)
                .align_y(Align::Center)
                .on_edit(lens),
        )
}

/// Rounds a list of items into fixed-size rows of growable columns.
pub fn grid_rows<T>(items: &[T], columns: usize, gap: f32, mut cell: impl FnMut(usize, &T) -> El) -> Vec<El> {
    let mut rows = Vec::new();
    for (row_idx, chunk) in items.chunks(columns).enumerate() {
        let mut r = row().key(format!("grid-row-{row_idx}")).w_full().gap(gap).items_start();
        for (i, item) in chunk.iter().enumerate() {
            let idx = row_idx * columns + i;
            r = r.child(cell(idx, item).grow(1.0).min_w(0.0));
        }
        for _ in chunk.len()..columns {
            r = r.child(el().grow(1.0).min_w(0.0));
        }
        rows.push(r);
    }
    rows
}

pub fn palette() -> Palette {
    Palette::dark()
}

