//! Launch bar: selected instance picker, launch status and play button.

mod play;
mod progress;
mod status;
mod trigger;

use less_ui::text_style;
use less_ui::{Palette, control, spacing};
use rune::{El, col, row, text};

use crate::state::LessState;

/// Builds the launch bar with the instance trigger, launch status, progress bar and play button.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the selected instance and launch phase.
/// * `p` - Resolved theme palette used for styling.
///
/// # Returns
///
/// The assembled launch bar column element.
///
/// # Examples
///
/// ```rust,ignore
/// let bar = launch_bar(&state, &palette);
/// ```
pub(crate) fn launch_bar(s: &LessState, p: &Palette) -> El {
    let phase = s.launch.phase();
    let inst = s.selected_instance();
    let has_instance = inst.is_some();
    let left = row()
        .center_y()
        .min_w(0.0)
        .child(trigger::instance_trigger(s, p));
    let play = play::play_button(s, p, has_instance, phase);
    let (status_label, status_detail) =
        status::launch_status(s, p, inst, has_instance, phase);
    let right = row()
        .center_y()
        .gap(spacing::S4)
        .child(
            col()
                .items_end()
                .gap(spacing::S0_5)
                .child(text(status_label).font(text_style::SM_MED).color(p.text))
                .child(text(status_detail).font(text_style::CAPTION).color(p.faint)),
        )
        .child(play);
    col()
        .key("launch-bar")
        .w_full()
        .fill(p.panel)
        .child(progress::launch_progress(p, s.launch.progress()))
        .child(
            row()
                .w_full()
                .h(control::LAUNCH_BAR)
                .px(spacing::S5)
                .center_y()
                .justify_between()
                .gap(spacing::S4)
                .child(left)
                .child(right),
        )
}