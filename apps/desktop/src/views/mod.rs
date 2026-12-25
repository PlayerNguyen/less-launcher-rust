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
use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{Icon, Palette, icon, progress_bar};
use rune::{Align, Color, Cx, El, ScrollSpec, TextStyle, Tx, col, el, row, text, text_input};

use crate::state::LessState;
use crate::widgets::{logo_mark, nav_item, status_ready, titlebar_icon_button};

pub fn view(s: &LessState, cx: &mut Cx<LessState>) -> El {
    let p = Palette::dark();
    let lang = s.lang;
    if !s.onboarded {
        return onboarding::view(s, &p);
    }
    let mut overlays = Vec::new();
    let content = match s.nav {
        Nav::Home => home::view(s, &p),
        Nav::Instances => instances::view(s, &p),
        Nav::Discover => discover::view(s, &p),
        Nav::Accounts => accounts::view(s, &p),
        Nav::Console => console::view(s, &p),
        Nav::Settings => settings::view(s, &p, &mut overlays),
    };
    let screen = col()
        .key("app-window")
        .w_full()
        .h_full()
        .fill(p.bg)
        .child(titlebar(&p, lang, cx.is_maximized(), s.sidebar_compact))
        .child(el().w_full().h(1.0).fill(p.line_soft))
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
                        .fill(p.bg)
                        .child(
                            col()
                                .key("content-scroll")
                                .grow(1.0)
                                .min_h(0.0)
                                .scroll(ScrollSpec::default())
                                .px(28.0)
                                .pt(26.0)
                                .pb(30.0)
                                .gap(20.0)
                                .child(content),
                        )
                        .child(el().w_full().h(1.0).fill(p.line_soft))
                        .child(launch_bar(s, &p)),
                ),
        );

    if s.dialog != crate::state::Dialog::None {
        overlays::dialog(s, &p, &mut overlays);
    }
    if s.instance_menu_open {
        overlays.extend(overlays::instance_menu(s, &p));
    }
    if s.java_dialog.is_some() {
        overlays.push(overlays::java_profile_dialog(s, &p));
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

fn titlebar(p: &Palette, lang: Lang, maximized: bool, compact: bool) -> El {
    // On macOS the window keeps AppKit's traffic lights at the leading edge, so the brand
    // leaves room for them and the app doesn't draw its own caption buttons.
    let macos = cfg!(target_os = "macos");
    let brand = if compact {
        let brand = row()
            .key("titlebar-brand")
            .w(sidebar_width(true))
            .h_full()
            .center()
            .shrink_by(0.0)
            .instant_changes();
        if macos {
            // The compact brand column holds the traffic lights; there is no room for the logo.
            brand
        } else {
            brand.child(logo_mark(p, 21.0))
        }
    } else {
        row()
            .key("titlebar-brand")
            .w(sidebar_width(false))
            .h_full()
            .pl(if macos { crate::MAC_TRAFFIC_LIGHTS_INSET + 12.0 } else { 14.0 })
            .pr(10.0)
            .center_y()
            .gap(9.0)
            .shrink_by(0.0)
            .instant_changes()
            .child(logo_mark(p, 21.0))
            .child(text("Less Launcher").font(text_style::BRAND).color(p.text_strong))
    };

    let titlebar = row()
        .key("titlebar")
        .w_full()
        .h(crate::TITLEBAR_HEIGHT)
        .center_y()
        .fill(p.panel)
        .window_drag()
        .child(brand)
        .child(el().w(1.0).h(12.0).fill(p.line).a11y_hidden())
        .child(
            row()
                .grow(1.0)
                .min_w(0.0)
                .h_full()
                .pl(12.0)
                .center_y()
                .gap(9.0)
                .child(
                    text("v0.0.1-alpha")
                        .font(text_style::mono(10.5, 500.0))
                        .color(p.faint),
                )
                .child(row().w(8.0).h(1.0))
                .child(status_ready(p, lang)),
        );

    if macos {
        titlebar
    } else {
        titlebar.child(
            row()
                .center_y()
                .gap(2.0)
                .pr(14.0)
                .child(titlebar_icon_button(
                    p,
                    "win-min",
                    i18n::tr(lang, Key::WinMinimize),
                    Icon::Minus,
                    false,
                    |_s: &mut LessState, tx: &mut Tx| {
                        tx.minimize();
                    },
                ))
                .child(titlebar_icon_button(
                    p,
                    "win-max",
                    i18n::tr(lang, if maximized { Key::WinRestore } else { Key::WinMaximize }),
                    if maximized { Icon::Copy } else { Icon::Square },
                    false,
                    |_s: &mut LessState, tx: &mut Tx| {
                        tx.toggle_maximized();
                    },
                ))
                .child(titlebar_icon_button(
                    p,
                    "win-close",
                    i18n::tr(lang, Key::WinClose),
                    Icon::X,
                    true,
                    |_s: &mut LessState, tx: &mut Tx| {
                        tx.close_window();
                    },
                )),
        )
    }
}

const SIDEBAR_WIDTH: f32 = 226.0;
/// On macOS the compact column must fit the native traffic lights (76 pt).
const SIDEBAR_COMPACT_WIDTH: f32 = if cfg!(target_os = "macos") {
    crate::MAC_TRAFFIC_LIGHTS_INSET
} else {
    64.0
};
/// Matches the 1 pt divider plus the 78 pt launch bar at the bottom of the content column.
const SIDEBAR_FOOTER_HEIGHT: f32 = 79.0;

fn sidebar_width(compact: bool) -> f32 {
    if compact { SIDEBAR_COMPACT_WIDTH } else { SIDEBAR_WIDTH }
}

fn sidebar(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let compact = s.sidebar_compact;
    let nav = |key: &'static str, label: &'static str, glyph: Icon, target: Nav, badge: Option<usize>| {
        nav_item(p, key, label, glyph, s.nav == target, badge, compact, move |s: &mut LessState, _tx: &mut Tx| {
            s.switch_view(target);
        })
    };
    let account = s.active_account();
    let initials = account.initials();
    let account_label = i18n::tf(lang, Key::SidebarAccountLabel, &[("name", &account.username)]);
    let avatar = || {
        el()
            .size(30.0, 30.0)
            .radius(8.0)
            .center()
            .fill(p.raised)
            .border(1.0, p.line)
            .shrink()
            .child(text(initials.clone()).font(text_style::mono(10.5, 600.0)).color(p.accent_bright).a11y_hidden())
    };
    let go_accounts = |s: &mut LessState, _tx: &mut Tx| s.switch_view(Nav::Accounts);
    let account_card = if compact {
        el()
            .key("sidebar-account")
            .role("button")
            .label(account_label)
            .focusable(true)
            .size(40.0, 38.0)
            .center()
            .radius(9.0)
            .fill(Color::TRANSPARENT)
            .hover(p.card_hover)
            .press(p.raised)
            .on_press(go_accounts)
            .child(avatar())
    } else {
        row()
            .key("sidebar-account")
            .role("button")
            .label(account_label)
            .focusable(true)
            .w_full()
            .padding(8.0)
            .gap(10.0)
            .center_y()
            .radius(9.0)
            .fill(Color::TRANSPARENT)
            .hover(p.card_hover)
            .press(p.raised)
            .on_press(go_accounts)
            .child(avatar())
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(1.0)
                    .child(text(account.username.clone()).font(text_style::SMALL_MED).color(p.text).truncate().a11y_hidden())
                    .child(text(i18n::account_kind_label(lang, account.kind)).font(text_style::CAPTION).color(p.faint).truncate().a11y_hidden()),
            )
            .child(icon(Icon::ChevronRight, 14.0, p.dim))
    };

    let toggle = el()
        .key("sidebar-toggle")
        .role("button")
        .label(i18n::tr(lang, if compact { Key::SidebarExpand } else { Key::SidebarCollapse }))
        .focusable(true)
        .w(if compact { 40.0 } else { 28.0 })
        .h(28.0)
        .center()
        .radius(7.0)
        .fill(Color::TRANSPARENT)
        .hover(p.card_hover)
        .press(p.raised)
        .on_press(|s: &mut LessState, _tx: &mut Tx| s.sidebar_compact = !s.sidebar_compact)
        .child(icon(if compact { Icon::PanelLeftOpen } else { Icon::PanelLeftClose }, 15.0, p.muted));

    let header = if compact {
        row().w_full().h(28.0).center().child(toggle)
    } else {
        row()
            .w_full()
            .h(28.0)
            .center_y()
            .justify_between()
            .pl(10.0)
            .child(text(i18n::tr(lang, Key::SidebarWorkspace)).font(text_style::CAPTION).color(p.faint))
            .child(toggle)
    };

    col()
        .key("sidebar")
        .w(sidebar_width(compact))
        .h_full()
        .shrink_by(0.0)
        .fill(p.panel)
        .border_sides([0.0, 1.0, 0.0, 0.0], p.line_soft)
        .instant_changes()
        .justify_between()
        .child(
            col()
                .w_full()
                .padding(12.0)
                .gap(2.0)
                .child(header)
                .child(nav("home", i18n::tr(lang, Key::NavHome), Icon::Home, Nav::Home, None))
                .child(nav("instances", i18n::tr(lang, Key::NavInstances), Icon::Layers, Nav::Instances, None))
                .child(nav("discover", i18n::tr(lang, Key::NavDiscover), Icon::Compass, Nav::Discover, None))
                .child(nav("accounts", i18n::tr(lang, Key::NavAccounts), Icon::Users, Nav::Accounts, None))
                .child(nav("console", i18n::tr(lang, Key::NavConsole), Icon::Terminal, Nav::Console, Some(s.logs.len())))
                .child(nav("settings", i18n::tr(lang, Key::NavSettings), Icon::Settings, Nav::Settings, None)),
        )
        .child(
            col()
                .key("sidebar-footer")
                .w_full()
                .h(SIDEBAR_FOOTER_HEIGHT)
                .px(12.0)
                .center()
                .border_sides([1.0, 0.0, 0.0, 0.0], p.line_soft)
                .child(account_card),
        )
}

fn launch_bar(s: &LessState, p: &Palette) -> El {
    let lang = s.lang;
    let phase = s.launch.phase();
    let inst = s.selected_instance();
    let has_instance = inst.is_some();
    let instance_name = inst
        .map(|instance| instance.name.clone())
        .unwrap_or_else(|| i18n::tr(lang, Key::LaunchNoInstance).to_string());

    let trigger = row()
        .key("instance-trigger")
        .role("button")
        .label(i18n::tr(lang, Key::LaunchSelectInstance))
        .focusable(true)
        .padding(6.0)
        .gap(10.0)
        .center_y()
        .radius(10.0)
        .hover(p.raised)
        .press(p.raised_2)
        .on_press(|s: &mut LessState, tx: &mut Tx| s.toggle_instance_menu(tx))
        .child(
            el()
                .size(36.0, 36.0)
                .radius(9.0)
                .center()
                .fill(p.raised)
                .border(1.0, p.line_soft)
                .shrink()
                .child(icon(
                    Icon::Package,
                    17.0,
                    if has_instance { p.accent_bright } else { p.faint },
                )),
        )
        .child(
            col()
                .gap(1.0)
                .min_w(0.0)
                .child(text(i18n::tr(lang, Key::LaunchInstanceCaption)).font(text_style::CAPTION).color(p.faint))
                .child(
                    row()
                        .center_y()
                        .gap(5.0)
                        .child(text(instance_name).font(text_style::BODY_SEMIBOLD).color(p.text_strong).truncate())
                        .child(icon(Icon::ChevronDown, 14.0, p.faint)),
                ),
        );

    let left = row().center_y().min_w(0.0).child(trigger);

    let running = phase.is_running();
    let busy = phase.is_busy();
    let (bg, hover, fg, glyph, shadow) = if !has_instance {
        (p.raised, p.raised, p.faint, Icon::Play, Color::TRANSPARENT)
    } else if running {
        (p.red, p.red_soft, p.bg_deep, Icon::Stop, p.red.alpha(0.16))
    } else if busy {
        (p.accent.alpha(0.22), p.accent.alpha(0.22), p.accent_bright, Icon::Play, Color::TRANSPARENT)
    } else {
        (p.accent, p.accent_hover, p.accent_ink, Icon::Play, p.accent.alpha(0.22))
    };
    let play_key = i18n::launch_button_label(lang, phase);
    let play = row()
        .key("play-btn")
        .role("button")
        .label(play_key)
        .focusable(true)
        .h(44.0)
        .px(22.0)
        .gap(8.0)
        .center_y()
        .radius(10.0)
        .fill(bg)
        .border(1.0, if busy { p.accent_line } else { Color::TRANSPARENT })
        .hover(hover)
        .press(hover)
        .shadow(3.0, 8.0, shadow)
        .motion(rune::tok::motion::SNAPPY)
        .on_press(|s: &mut LessState, tx: &mut Tx| s.handle_launch(tx))
        .child(icon(glyph, 14.0, fg))
        .child(text(play_key).font(TextStyle::new(13.5, 700.0)).color(fg).a11y_hidden());

    let progress_snapshot = s.launch.progress_snapshot();
    let show_progress = has_instance
        && phase.is_busy()
        && progress_snapshot.is_some_and(|snapshot| {
            snapshot.total_bytes > 0
                && matches!(
                    snapshot.stage,
                    less_launch::LaunchStage::Downloading
                        | less_launch::LaunchStage::Verifying
                        | less_launch::LaunchStage::Extracting
                        | less_launch::LaunchStage::Installing
                )
        });
    let status_label = if !has_instance {
        i18n::tr(lang, Key::LaunchNoInstance).to_string()
    } else if show_progress {
        progress_snapshot
            .map(|snapshot| i18n::launch_stage_label(lang, snapshot.stage).to_string())
            .unwrap_or_else(|| i18n::launch_status_label(lang, phase).to_string())
    } else {
        i18n::launch_status_label(lang, phase).to_string()
    };
    let status_detail = if show_progress {
        progress_snapshot
            .map(|snapshot| i18n::launch_progress_detail(lang, snapshot))
            .unwrap_or_default()
    } else {
        inst.map(|instance| format!("{} RAM  ·  JDK 21", instance.ram_label()))
            .unwrap_or_default()
    };
    let right = row()
        .center_y()
        .gap(16.0)
        .child(
            col()
                .items_end()
                .gap(2.0)
                .child(text(status_label).font(text_style::SMALL_MED).color(p.text))
                .child(
                    text(status_detail)
                        .font(text_style::CAPTION)
                        .color(p.faint),
                ),
        )
        .child(play);

    col()
        .key("launch-bar")
        .w_full()
        .fill(p.panel)
        .child(progress_bar(p, s.launch.progress(), 2.0))
        .child(
            row()
                .w_full()
                .h(76.0)
                .px(22.0)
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
        .placeholder(placeholder, p.faint)
        .color(p.text)
        .grow(1.0)
        .shrink()
        .h(38.0)
        .px(11.0)
        .radius(9.0)
        .fill(p.field)
        .border(1.0, p.line)
        .focus_border(p.accent_bright)
        .align_y(Align::Center)
        .on_edit(lens)
}

/// Search input with a leading icon and quiet field styling.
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
        .radius(9.0)
        .fill(p.field)
        .border(1.0, p.line)
        .child(icon(Icon::Search, 14.0, p.faint))
        .child(
            text_input(edit, TextStyle::new(12.5, 400.0))
                .key(key)
                .label(label)
                .placeholder(placeholder, p.faint)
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
