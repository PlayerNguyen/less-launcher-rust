//! Onboarding: pick an existing profile or create a new offline profile.

mod brand_panel;
mod create_profile;
mod profile_menu;
mod profile_picker;
mod profile_preview;

use less_ui::{Palette, control, spacing};
use rune::{El, ScrollSpec, col, el, row};

use super::delete_profile_dialog::delete_profile_dialog;
use super::toasts::toasts;
use crate::state::{Dialog, LessState};

/// Builds the onboarding screen with the brand panel, profile picker and create-profile form.
///
/// # Arguments
///
/// * `s` - Current launcher state providing accounts, draft input and overlay state.
/// * `p` - Resolved theme palette used for styling.
///
/// # Returns
///
/// The onboarding screen element, wrapped with any active overlays such as menus or dialogs.
///
/// # Examples
///
/// ```rust,ignore
/// let screen = view(&state, &palette);
/// ```
pub fn view(s: &LessState, p: &Palette) -> El {
    let left = brand_panel::brand_panel(s.lang, p);
    let content = col()
        .w_full()
        .max_w(430.0)
        .gap(spacing::S6)
        .child(profile_picker::profile_picker(s, p))
        .child(create_profile::create_profile(s, p));
    let right = col()
        .key("onboarding-panel")
        .w(510.0)
        .h_full()
        .fill(p.panel)
        .border_sides([0.0, 0.0, 0.0, control::BORDER], p.line_soft)
        .child(
            col().key("onboarding-scroll")
                .w_full()
                .h_full()
                .scroll(ScrollSpec::default())
                .items_center()
                .px(spacing::S10)
                .py(spacing::S8)
                .child(content),
        );
    let screen = row()
        .key("onboarding")
        .w_full()
        .h_full()
        .fill(p.bg)
        .child(left)
        .child(right);
    let mut overlays = Vec::new();
    if s.onboarding_profile_menu.is_some() {
        overlays.extend(profile_menu::profile_menu(s, p));
    }
    if matches!(s.dialog, Dialog::DeleteProfile(_)) {
        overlays.push(delete_profile_dialog(s, p));
    }
    if !s.toasts.is_empty() {
        overlays.push(toasts(s, p));
    }
    if overlays.is_empty() {
        return screen;
    }
    el().key("onboarding-root")
        .w_full()
        .h_full()
        .child(screen)
        .children(overlays)
}
