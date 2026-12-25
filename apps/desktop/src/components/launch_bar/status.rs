//! Launch status label and detail text.

use less_core::Instance;
use less_i18n::{self as i18n, Key};
use less_launch::LaunchPhase;
use less_ui::Palette;

use crate::state::LessState;

pub(super) fn launch_status(
    s: &LessState,
    p: &Palette,
    inst: Option<&Instance>,
    has_instance: bool,
    phase: LaunchPhase,
) -> (String, String) {
    let lang = s.lang;
    let _ = p;
    let progress_snapshot = s.launch.progress_snapshot();
    let show_progress = has_instance
        && phase.is_busy()
        && progress_snapshot.is_some_and(|snapshot| {
            snapshot.total_bytes > 0
                && matches!(
                    snapshot.stage,
                    less_launch::LaunchStage::Downloading
                        | less_launch::LaunchStage::Verifying
                        | less_launch::LaunchStage::Extracting
                        | less_launch::LaunchStage::Installing
                )
        });
    let status_label = if !has_instance {
        i18n::tr(lang, Key::LaunchNoInstance).to_string()
    } else if show_progress {
        progress_snapshot
            .map(|snapshot| i18n::launch_stage_label(lang, snapshot.stage).to_string())
            .unwrap_or_else(|| i18n::launch_status_label(lang, phase).to_string())
    } else {
        i18n::launch_status_label(lang, phase).to_string()
    };
    let status_detail = if show_progress {
        progress_snapshot
            .map(|snapshot| i18n::launch_progress_detail(lang, snapshot))
            .unwrap_or_default()
    } else {
        inst.map(|instance| format!("{} RAM  ·  JDK 21", instance.ram_label()))
            .unwrap_or_default()
    };
    (status_label, status_detail)
}
