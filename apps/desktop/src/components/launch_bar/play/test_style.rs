use less_i18n::Lang;
use less_launch::LaunchPhase;
use less_ui::{Icon, Palette};
use rune::Color;

use super::PlayTone;

fn tone(has_instance: bool, phase: LaunchPhase) -> PlayTone {
    PlayTone::for_state(&Palette::dark(), has_instance, phase)
}


#[test]
fn unavailable_button_stays_static_and_muted() {
    let t = tone(false, LaunchPhase::Idle);
    assert!(t.ring.is_none());
    assert!(!t.pulse);
    assert!(!t.pixels);
    assert_eq!(t.icon, Icon::Play);
}

#[test]
fn idle_button_uses_portal_pulse_and_play_glyph() {
    let t = tone(true, LaunchPhase::Idle);
    assert!(t.ring.is_some());
    assert!(t.pulse);
    assert!(!t.spinner);
    assert!(t.pixels);
    assert_eq!(t.pixel_rest_opacity, 0.0);
    assert_eq!(t.icon, Icon::Play);
}

#[test]
fn busy_phases_use_spinner_and_ambient_pixels() {
    for phase in [
        LaunchPhase::Preparing,
        LaunchPhase::Resources,
        LaunchPhase::StartingJvm,
    ] {
        let t = tone(true, phase);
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
    assert!(t.ring.is_some());
    assert_eq!(t.icon, Icon::Stop);
}

#[test]
fn light_theme_button_text_contrasts_with_its_surface() {
    let contrast = |a: Color, b: Color| {
        let (hi, lo) = if a.luminance() > b.luminance() {
            (a, b)
        } else {
            (b, a)
        };
        (hi.luminance() + 0.05) / (lo.luminance() + 0.05)
    };
    let p = Palette::light();
    for phase in [
        LaunchPhase::Idle,
        LaunchPhase::Preparing,
        LaunchPhase::Running,
    ] {
        let t = PlayTone::for_state(&p, true, phase);
        assert!(
            contrast(t.fg, t.surface_top) >= 4.5,
            "{phase:?} light button contrast too low"
        );
        assert!(
            contrast(t.fg, t.surface_bottom) >= 4.5,
            "{phase:?} light button contrast too low"
        );
    }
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
