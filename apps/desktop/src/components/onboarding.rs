//! Onboarding: pick an existing profile or create a new offline profile.

mod background;
mod brand_panel;
mod create_profile;
mod profile_menu;
mod profile_picker;
mod profile_preview;

use less_ui::{Palette, control, spacing};
use rune::{El, ScrollSpec, col, el, row};

use super::delete_profile_dialog::delete_profile_dialog;
use super::onboarding_header_selects::header_selects;
use super::toasts::toasts;
use crate::TITLEBAR_HEIGHT;
use crate::state::{Dialog, LessState};

pub fn view(s: &LessState, p: &Palette) -> El {
    let left = brand_panel::brand_panel(s.lang, p);
    let content = col()
        .w_full()
        .max_w(430.0)
        .gap(spacing::S6)
        .child(profile_picker::profile_picker(s, p))
        .child(create_profile::create_profile(s, p));
    let mut header = row()
        .key("onboarding-header")
        .w_full()
        .justify_end()
        .center_y()
        .gap(spacing::S2)
        .px(spacing::S10)
        .pt(TITLEBAR_HEIGHT + spacing::S2);
    for select in header_selects(s, p) {
        header = header.child(select);
    }
    let right = col()
        .key("onboarding-panel")
        .w(510.0)
        .h_full()
        .fill(p.panel)
        .border_sides([0.0, 0.0, 0.0, control::BORDER], p.line_soft)
        .child(header)
        .child(
            col().key("onboarding-scroll")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .items_center()
                .justify_center()
                .px(spacing::S10)
                .pb(spacing::S8)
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
