//! Launch/stop play button.

mod content;
mod frame;
mod pixels;
mod progress;
mod style;

#[cfg(test)]
#[path = "test_play.rs"]
mod tests;

use less_i18n::{self as i18n};
use less_launch::LaunchPhase;
use less_ui::Palette;
use rune::El;

use crate::state::LessState;

pub(super) fn play_button(
    s: &LessState,
    p: &Palette,
    has_instance: bool,
    phase: LaunchPhase,
) -> El {
    let tone = style::PlayTone::for_state(p, has_instance, phase);
    let label = i18n::launch_button_label(s.lang, phase);
    let content = content::play_content(&tone, label);
    let progress = (tone.kind == style::ToneKind::Busy)
        .then(|| progress::launch_progress(p, s.launch.progress()));
    frame::play_frame(p, &tone, label, content, progress)
}
