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
fn segmented_progress_sits_at_the_top_of_the_launch_bar() {
    let mut rt = runtime();
    let play = rt.presented("play-btn").expect("play button").0;
    assert_eq!(play[3], less_ui::control::BUTTON_LG);
    let bar = rt.presented("launch-bar").expect("launch bar").0;
    assert!(play[0] >= bar[0] && play[0] + play[2] <= bar[0] + bar[2]);
    assert!(rt.find("play-pulse").is_some());
    assert!(rt.find("launch-progress").is_some());

    let progress = rt
        .presented("launch-progress")
        .expect("scoreboard progress bar")
        .0;
    assert_eq!(progress[0], bar[0]);
    assert_eq!(progress[1], bar[1]);
    assert_eq!(progress[2], bar[2]);
    assert_eq!(progress[3], less_ui::control::LAUNCH_PROGRESS);
    assert!(progress[1] + progress[3] <= play[1]);
    let idle_fill = rt
        .presented("launch-progress-fill")
        .expect("progress fill")
        .0;
    assert!(idle_fill[2] < 1.0);

    click(&mut rt, "play-btn");
    rt.frame(0.016);
    assert_eq!(rt.state.launch.phase(), LaunchPhase::Preparing);
    let busy_fill = rt
        .presented("launch-progress-fill")
        .expect("busy progress fill")
        .0;
    assert!(busy_fill[2] > idle_fill[2]);

    for _ in 0..30 {
        rt.frame(0.1);
    }
    assert_eq!(rt.state.launch.phase(), LaunchPhase::Running);
    let running_fill = rt
        .presented("launch-progress-fill")
        .expect("running progress fill")
        .0;
    assert!(running_fill[2] > busy_fill[2]);

    click(&mut rt, "play-btn");
    assert_eq!(rt.state.launch.phase(), LaunchPhase::Idle);
    assert!(rt.find("launch-progress").is_some());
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
    assert!(rt.find("launch-progress").is_some());

    click(&mut rt, "play-btn");
    assert_eq!(rt.state.launch.phase(), LaunchPhase::Idle);
}
