use less_core::Nav;
use less_ui::{Palette, radius};
use rune::{AppSpec, Color, ElementInfo, Env, Runtime};

use crate::state::LessState;

const DT: f64 = 1.0 / 60.0;

fn assert_color_close(actual: Option<Color>, expected: Color, what: &str) {
    let actual = actual.unwrap_or_else(|| panic!("{what}: expected {expected:?}, got none"));
    let close = (actual.r - expected.r).abs() < 0.01
        && (actual.g - expected.g).abs() < 0.01
        && (actual.b - expected.b).abs() < 0.01
        && (actual.a - expected.a).abs() < 0.01;
    assert!(close, "{what}: expected {expected:?}, got {actual:?}");
}

fn runtime() -> Runtime<LessState> {
    let spec = AppSpec {
        init: crate::state::demo_state,
        ..crate::app_spec()
    };
    let mut rt = rune::App::new(spec).headless_runtime((1360.0, 860.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt
}

fn settle(rt: &mut Runtime<LessState>) {
    for _ in 0..30 {
        rt.frame(DT);
    }
}

fn element(rt: &Runtime<LessState>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("missing element {key}"))
}

fn hover(rt: &mut Runtime<LessState>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("missing element {key}"));
    rt.pointer_move(x, y);
    rt.frame(0.0);
    settle(rt);
}

#[test]
fn quick_see_all_hover_tints_text_without_painting_an_overlay() {
    let mut rt = runtime();
    let p = Palette::for_theme(rt.state.theme);
    let label = element(&rt, "quick-see-all-label");
    assert_eq!(label.text_color, Some(p.accent_bright));
    assert_eq!(label.effective_fill, None);
    assert_eq!(element(&rt, "quick-see-all").effective_fill, None);

    hover(&mut rt, "quick-see-all");

    let label = element(&rt, "quick-see-all-label");
    assert_color_close(label.text_color, p.text_strong, "hovered label colour");
    assert_eq!(label.effective_fill, None);
    assert_eq!(element(&rt, "quick-see-all").effective_fill, None);
}

#[test]
fn quick_see_all_click_still_switches_to_instances() {
    let mut rt = runtime();
    let (x, y) = rt.find("quick-see-all").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.0);
    assert_eq!(rt.state.nav, Nav::Instances);
    assert!(rt.find("view-instances").is_some());
}

#[test]
fn home_cards_clip_hovered_rows_to_their_rounded_corners() {
    let mut rt = runtime();
    let p = Palette::for_theme(rt.state.theme);
    for key in ["quick-card", "feed-card"] {
        let card = element(&rt, key);
        assert_eq!(card.radius, radius::R2XL, "{key} radius");
        assert!(card.clips, "{key} must clip hovered rows to its rounded corners");
    }

    let row_key = format!(
        "quick-{}",
        rt.state.instances.iter().take(3).last().unwrap().id
    );
    hover(&mut rt, &row_key);

    let card = element(&rt, "quick-card");
    assert_eq!(card.radius, radius::R2XL);
    assert!(card.clips);
    let row = element(&rt, &row_key);
    assert!(row.hover > 0.0, "quick row should report hover");
    assert_color_close(row.effective_fill, p.card_hover, "hovered row fill");
}
