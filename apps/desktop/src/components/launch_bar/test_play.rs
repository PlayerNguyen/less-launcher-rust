use less_launch::LaunchPhase;
use rune::{AppSpec, Env};

use crate::state::{LessState, demo_state};

fn runtime() -> rune::Runtime<LessState> {
    let spec = AppSpec {
        init: demo_state,
        ..crate::app_spec()
    };
    let mut rt = rune::App::new(spec).headless_runtime((1360.0, 860.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt
}

fn click(rt: &mut rune::Runtime<LessState>, key: &str) {
    let (x, y) = rt.find(key).unwrap();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.0);
}

#[test]
fn portal_button_keeps_height_and_swaps_progress_across_phases() {
    let mut rt = runtime();
    let play = rt.presented("play-btn").expect("play button").0;
    assert_eq!(play[3], less_ui::control::BUTTON_LG);
    let bar = rt.presented("launch-bar").expect("launch bar").0;
    assert!(play[0] >= bar[0] && play[0] + play[2] <= bar[0] + bar[2]);
    assert!(rt.find("play-pulse").is_some());
    assert!(rt.find("play-progress").is_none());

    click(&mut rt, "play-btn");
    assert_eq!(rt.state.launch.phase(), LaunchPhase::Preparing);
    assert!(rt.find("play-progress").is_some());
    assert!(rt.find("play-progress-fill").is_some());

    for _ in 0..30 {
        rt.frame(0.1);
    }
    assert_eq!(rt.state.launch.phase(), LaunchPhase::Running);
    assert!(rt.find("play-progress").is_none());

    click(&mut rt, "play-btn");
    assert_eq!(rt.state.launch.phase(), LaunchPhase::Idle);
    assert!(rt.find("play-progress").is_none());
}

#[test]
fn unavailable_play_button_has_no_pulse_and_does_not_launch() {
    let mut rt = runtime();
    rt.update(|s, _| {
        s.instances.clear();
        s.selected_instance.clear();
    });
    rt.frame(0.0);
    assert!(rt.find("play-btn").is_some());
    assert!(rt.find("play-pulse").is_none());
    assert!(rt.find("play-progress").is_none());

    click(&mut rt, "play-btn");
    assert_eq!(rt.state.launch.phase(), LaunchPhase::Idle);
}
