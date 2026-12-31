//! Title bar: brand, contextual nav/update slot and window caption buttons.

use less_ui::Palette;
use less_ui::text_style;
use less_ui::{control, spacing};
use rune::{El, el, row, text};

use super::logo_mark::logo_mark;
use super::sidebar::sidebar_width;
use super::titlebar_nav::{discovery_nav, instance_nav};
use super::titlebar_update::update_indicator;
use super::window_controls::window_controls;
use less_core::Nav;

use crate::state::LessState;

/// Builds the custom title bar with brand area, contextual nav, update indicator and controls.
///
/// # Arguments
///
/// * `s` - Current launcher state providing navigation, compact mode and update status.
/// * `p` - Resolved color palette for the active theme.
/// * `maximized` - Whether the window is currently maximized.
///
/// # Returns
///
/// A title bar row element with the brand block, optional instance nav and update indicator,
/// and window caption controls on non-macOS platforms.
///
/// # Examples
///
/// ```rust,ignore
/// let bar = titlebar(&state, &p, false);
/// ```
pub(crate) fn titlebar(s: &LessState, p: &Palette, maximized: bool) -> El {
    let compact = s.sidebar_compact;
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
            .pl(if macos {
                crate::MAC_TRAFFIC_LIGHTS_INSET + 12.0
            } else {
                spacing::S3_5
            })
            .pr(spacing::S2_5)
            .center_y()
            .gap(spacing::S2)
            .shrink_by(0.0)
            .instant_changes()
            .child(logo_mark(p, 21.0))
            .child(
                text("Less Launcher")
                    .font(text_style::BRAND)
                    .color(p.text_strong),
            )
    };

    let mut content = row()
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .pl(spacing::S3)
        .center_y()
        .gap(spacing::S3);
    if s.nav == Nav::InstanceSettings {
        content = content.child(instance_nav(s, p));
    } else if s.nav == Nav::Discover && s.discovery_detail.is_some() {
        content = content.child(discovery_nav(s, p));
    }
    if let Some(indicator) = update_indicator(s, p) {
        content = content.child(indicator);
    }

    let titlebar = row()
        .key("titlebar")
        .w_full()
        .h(control::TITLEBAR)
        .center_y()
        .fill(p.panel)
        .window_drag()
        .child(brand)
        .child(
            el().w(control::BORDER)
                .h(spacing::S3)
                .fill(p.line)
                .a11y_hidden(),
        )
        .child(content);

    if macos {
        titlebar
    } else {
        titlebar.child(window_controls(s, p, maximized))
    }
}
