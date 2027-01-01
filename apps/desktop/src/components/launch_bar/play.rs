//! Launch/stop play button.

mod content;
mod frame;
mod pixels;
mod ring;
mod style;

#[cfg(test)]
#[path = "test_play.rs"]
mod tests;

use less_i18n::{self as i18n};
use less_launch::LaunchPhase;
use less_ui::Palette;
use rune::El;

use crate::state::LessState;

/// Builds the play/stop button for the current launch state.
///
/// # Arguments
///
/// * `s` - Current launcher state used for the active language.
/// * `p` - Resolved theme palette used for styling.
/// * `has_instance` - Whether an instance is currently selected.
/// * `phase` - Current launch phase controlling the button tone and label.
///
/// # Returns
///
/// The framed play button element with its icon and label content.
///
/// # Examples
///
/// ```rust,ignore
/// let button = play_button(&state, &palette, true, LaunchPhase::Idle);
/// ```
pub(super) fn play_button(
    s: &LessState,
    p: &Palette,
    has_instance: bool,
    phase: LaunchPhase,
) -> El {
    let tone = style::PlayTone::for_state(p, has_instance, phase);
    let label = i18n::launch_button_label(s.lang, phase);
    let content = content::play_content(&tone, label);
    frame::play_frame(p, &tone, label, content)
}
