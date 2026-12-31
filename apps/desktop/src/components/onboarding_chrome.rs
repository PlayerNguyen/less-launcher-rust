//! Window drag band and caption controls for the first-run onboarding screen.

use less_ui::Palette;
use rune::{El, row};

use super::window_controls::window_controls;
use crate::TITLEBAR_HEIGHT;
use crate::state::LessState;

/// Transparent top band that lets the onboarding window be dragged and, on Windows/Linux,
/// hosts the minimize/maximize/close caption buttons. On macOS the native traffic lights sit
/// over the leading edge, so only the drag band is drawn.
///
/// # Arguments
///
/// * `s` - Current launcher state forwarded to the window controls.
/// * `p` - Resolved theme palette used for styling.
/// * `maximized` - Whether the window is currently maximized.
///
/// # Returns
///
/// A drag-band row element, with window controls appended on non-macOS targets.
///
/// # Examples
///
/// ```rust,ignore
/// let chrome = onboarding_chrome(&state, &palette, false);
/// ```
pub(crate) fn onboarding_chrome(s: &LessState, p: &Palette, maximized: bool) -> El {
    let band = row()
        .key("onboarding-titlebar")
        .absolute(0.0, 0.0)
        .w_full()
        .h(TITLEBAR_HEIGHT)
        .window_drag();
    if cfg!(target_os = "macos") {
        band
    } else {
        band.justify_end()
            .center_y()
            .child(window_controls(s, p, maximized))
    }
}
