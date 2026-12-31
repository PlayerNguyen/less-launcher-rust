//! Root view: title bar, sidebar, scrollable content, launch bar and overlays.
//!
//! Every UI piece lives in its own module under `components/`.

mod about_dialog;
mod back_navigation;
mod account_bits;
mod accounts;
mod active_badge;
mod add_account_dialog;
mod console;
mod console_rows;
mod create_instance_dialog;
mod delete_instance_dialog;
mod delete_profile_dialog;
mod dialog;
mod dialog_layout;
mod dialog_shell;
mod discover;
mod edit_instance_dialog;
mod form_error;
mod grid_rows;
mod home;
mod instance_actions;
mod instance_menu;
mod instance_summary;
mod instances;
mod java_profile_dialog;
mod jre_download_table;
mod launch_bar;
mod loader_visual;
mod logo_mark;
mod logout_dialog;
mod meta_chip;
mod nav_item;
mod onboarding;
mod onboarding_chrome;
mod read_only_row;
mod release_notes_dialog;
mod selectable_title;
mod settings;
mod sidebar;
mod titlebar;
mod titlebar_icon_button;
mod titlebar_nav;
mod titlebar_update;
mod toasts;
mod window_controls;

#[cfg(test)]
mod test_console;
#[cfg(test)]
mod test_dialog_layout;
#[cfg(test)]
mod test_home;

use less_core::Nav;
use less_ui::Palette;
use rune::{Cx, El, ScrollSpec, col, el, row};

use crate::state::{Dialog, LessState};

/// Window size passed to modal dialogs that adapt to the viewport.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DialogViewport {
    pub width: f32,
    pub height: f32,
}

/// Builds the root application view including onboarding or the main window and overlays.
///
/// # Arguments
///
/// * `s` - Current launcher state controlling navigation, dialogs, menus and toasts.
/// * `cx` - Rune context providing window size and maximized state.
///
/// # Returns
///
/// The root `less-root` element for the current application state.
///
/// # Examples
///
/// ```rust,ignore
/// let root = view(&state, &mut cx);
/// ```
pub fn view(s: &LessState, cx: &mut Cx<LessState>) -> El {
    let p = Palette::for_theme(s.theme);
    if !s.onboarded {
        return el()
            .key("less-root")
            .w_full()
            .h_full()
            .child(onboarding::view(s, &p))
            .child(onboarding_chrome::onboarding_chrome(
                s,
                &p,
                cx.is_maximized(),
            ));
    }
    let mut overlays = Vec::new();
    let content = match s.nav {
        Nav::Home => home::view(s, &p),
        Nav::Instances => instances::view(s, &p, cx.window_width()),
        Nav::Discover => discover::view(s, &p, cx.window_width(), &mut overlays),
        Nav::Accounts => accounts::view(s, &p),
        Nav::Console => console::view(s, &p),
        Nav::Settings => settings::general_view(s, &p, &mut overlays),
        Nav::InstanceSettings => settings::instance_view(s, &p, &mut overlays),
    };
    let screen = col()
        .key("app-window")
        .w_full()
        .h_full()
        .fill(p.bg)
        .child(titlebar::titlebar(s, &p, cx.is_maximized()))
        .child(el().w_full().h(less_ui::control::BORDER).fill(p.line_soft))
        .child(
            row()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .child(sidebar::sidebar(s, &p))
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
                                .px(less_ui::spacing::S7)
                                .pt(less_ui::spacing::S6)
                                .pb(less_ui::spacing::S8)
                                .gap(less_ui::spacing::S5)
                                .child(content),
                        )
                        .child(el().w_full().h(less_ui::control::BORDER).fill(p.line_soft))
                        .child(launch_bar::launch_bar(s, &p)),
                ),
        );

    if s.sidebar_account_menu_open {
        overlays.extend(sidebar::account_menu(s, &p));
    }
    if s.instance_actions_menu.is_some() {
        overlays.extend(instance_actions::instance_actions_menu(s, &p));
    }
    if s.dialog != Dialog::None {
        dialog::dialog(
            s,
            &p,
            &mut overlays,
            DialogViewport {
                width: cx.window_width(),
                height: cx.window_height(),
            },
        );
    }
    if s.instance_menu_open {
        overlays.extend(instance_menu::instance_menu(s, &p));
    }
    if s.java_dialog.is_some() {
        overlays.push(java_profile_dialog::java_profile_dialog(s, &p));
    }
    if !s.toasts.is_empty() {
        overlays.push(toasts::toasts(s, &p));
    }
    el().key("less-root")
        .w_full()
        .h_full()
        .on_button(|s: &mut LessState, button, tx| {
            back_navigation::handle_button(s, button, tx)
        })
        .on_back_gesture(|s: &mut LessState, event, tx| {
            back_navigation::handle_gesture(s, event, tx)
        })
        .child(screen.w_full().h_full())
        .children(overlays)
}
