use less_i18n::Lang;
use less_launch::LaunchPhase;
use less_ui::{Icon, Palette};

use super::{PlayTone, ToneKind};

fn tone(has_instance: bool, phase: LaunchPhase) -> PlayTone {
    PlayTone::for_state(&Palette::dark(), has_instance, phase)
}

#[test]
fn unavailable_button_stays_static_and_muted() {
    let t = tone(false, LaunchPhase::Idle);
    assert_eq!(t.kind, ToneKind::Unavailable);
    assert!(t.ring.is_none());
    assert!(!t.pulse);
    assert!(!t.pixels);
    assert_eq!(t.icon, Icon::Play);
}

#[test]
fn idle_button_uses_portal_pulse_and_play_glyph() {
    let t = tone(true, LaunchPhase::Idle);
    assert_eq!(t.kind, ToneKind::Idle);
    assert!(t.ring.is_some());
    assert!(t.pulse);
    assert!(!t.spinner);
    assert!(t.pixels);
    assert_eq!(t.pixel_rest_opacity, 0.0);
    assert_eq!(t.icon, Icon::Play);
}

#[test]
fn busy_phases_use_spinner_and_progress() {
    for phase in [
        LaunchPhase::Preparing,
        LaunchPhase::Resources,
        LaunchPhase::StartingJvm,
    ] {
        let t = tone(true, phase);
        assert_eq!(t.kind, ToneKind::Busy);
        assert!(t.ring.is_some());
        assert!(t.spinner);
        assert!(t.pixels);
        assert_eq!(t.pixel_rest_opacity, 1.0);
        assert_eq!(t.icon, Icon::Box);
    }
}

#[test]
fn running_button_keeps_danger_stop_semantics() {
    let t = tone(true, LaunchPhase::Running);
    assert_eq!(t.kind, ToneKind::Running);
    assert!(t.ring.is_some());
    assert_eq!(t.icon, Icon::Stop);
}

#[test]
fn labels_are_unchanged_for_both_languages() {
    assert_eq!(
        less_i18n::launch_button_label(Lang::En, LaunchPhase::Idle),
        "Launch"
    );
    assert_eq!(
        less_i18n::launch_button_label(Lang::Vi, LaunchPhase::Idle),
        "Khởi chạy"
    );
    assert_eq!(
        less_i18n::launch_button_label(Lang::En, LaunchPhase::Running),
        "Stop"
    );
    assert_eq!(
        less_i18n::launch_button_label(Lang::Vi, LaunchPhase::Running),
        "Dừng"
    );
}
