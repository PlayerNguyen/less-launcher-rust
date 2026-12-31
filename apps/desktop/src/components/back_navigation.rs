//! Back gesture and extra mouse-button navigation for Discovery detail views.

use less_core::Nav;
use rune::{BackGestureEvent, PointerButton, Tx};

use crate::state::LessState;

/// Handles extra mouse/trackpad back buttons at the application root.
/// # Arguments
/// * `s` - Current launcher state.
/// * `button` - Pointer button that was pressed.
/// * `tx` - Rune transaction for navigation side effects.
/// # Returns
/// `true` when the back action was consumed, otherwise `false`.
/// # Examples
/// ```rust,ignore
/// let handled = handle_button(s, button, tx);
/// ```
pub(super) fn handle_button(s: &mut LessState, button: PointerButton, tx: &mut Tx) -> bool {
    if button != PointerButton::Back {
        return false;
    }
    consume_back(s, tx)
}

/// Handles predictive back gesture events at the application root.
/// # Arguments
/// * `s` - Current launcher state.
/// * `event` - Back gesture lifecycle event.
/// * `tx` - Rune transaction for navigation side effects.
/// # Returns
/// `true` when the gesture was consumed, otherwise `false`.
/// # Examples
/// ```rust,ignore
/// let handled = handle_gesture(s, event, tx);
/// ```
pub(super) fn handle_gesture(s: &mut LessState, event: BackGestureEvent, tx: &mut Tx) -> bool {
    if !can_go_back(s) {
        return false;
    }
    if matches!(event, BackGestureEvent::Committed) {
        consume_back(s, tx);
    }
    true
}

/// Checks whether the current view has an open Discovery back target.
/// # Arguments
/// * `s` - Current launcher state.
/// # Returns
/// `true` when the installed resource menu or resource detail can be closed.
/// # Examples
/// ```rust,ignore
/// let enabled = can_go_back(s);
/// ```
fn can_go_back(s: &LessState) -> bool {
    s.discovery_installed_menu.is_some()
        || (s.nav == Nav::Discover && s.discovery_detail.is_some())
}

/// Performs one back navigation step in the Discovery detail hierarchy.
/// # Arguments
/// * `s` - Current launcher state.
/// * `tx` - Rune transaction for scroll/timer side effects.
/// # Returns
/// `true` when a menu or detail view was closed, otherwise `false`.
/// # Examples
/// ```rust,ignore
/// let handled = consume_back(s, tx);
/// ```
fn consume_back(s: &mut LessState, tx: &mut Tx) -> bool {
    if s.discovery_installed_menu.is_some() {
        s.close_discovery_installed_menu();
        s.arm_timers(tx);
        return true;
    }
    if s.nav == Nav::Discover && s.discovery_detail.is_some() {
        s.back_from_discovery_detail(tx);
        return true;
    }
    false
}
