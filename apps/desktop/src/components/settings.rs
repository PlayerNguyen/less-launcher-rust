//! Settings views: launcher-wide General settings and per-instance settings.

mod about_section;
mod display_card;
mod general;
mod instance;
mod instances_section;
mod java_card;
mod java_list;
mod java_section;
mod language_card;
mod launch_cards;
mod layout;
mod ram_card;
mod resolution_card;
mod shell;
mod theme_card;
mod updates_section;

use less_ui::Palette;
use rune::El;

use crate::state::LessState;

/// Builds the launcher-wide General settings view.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the active section and settings values.
/// * `p` - Resolved theme palette used for styling.
/// * `overlays` - Overlay element list that sections may append to.
///
/// # Returns
///
/// The General settings page element.
///
/// # Examples
///
/// ```rust,ignore
/// let page = general_view(&state, &palette, &mut overlays);
/// ```
pub(crate) fn general_view(s: &LessState, p: &Palette, overlays: &mut Vec<El>) -> El {
    general::view(s, p, overlays)
}

/// Builds the per-instance settings view.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the active section and selected instance.
/// * `p` - Resolved theme palette used for styling.
/// * `_overlays` - Unused overlay element list kept for signature parity with the general view.
///
/// # Returns
///
/// The per-instance settings page element.
///
/// # Examples
///
/// ```rust,ignore
/// let page = instance_view(&state, &palette, &mut overlays);
/// ```
pub(crate) fn instance_view(s: &LessState, p: &Palette, _overlays: &mut Vec<El>) -> El {
    instance::view(s, p)
}
